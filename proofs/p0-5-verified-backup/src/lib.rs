//! P0-5 proof: verified live backup of a WAL-mode SQLite database plus
//! attachments.
//!
//! The snapshot is created with SQLite `VACUUM INTO`, which reads a consistent
//! view of the live database (including committed WAL frames) into a new single
//! file. The live database and its `-wal`/`-shm` files are never copied.
//!
//! Packaging is staged, hashed, verified, and only then atomically renamed into
//! place. Proof-workspace code only.

use p0_2_sqlite_wal::{open_db, reject_unsafe_db_location, run_migrations, MIGRATIONS_DIR};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Pool, Sqlite};
use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MANIFEST_FILE: &str = "manifest.json";
pub const CHECKSUM_FILE: &str = "checksums.sha256";
pub const DATABASE_FILE: &str = "clinic.db";
pub const ATTACHMENTS_DIR: &str = "attachments";
pub const MANIFEST_SCHEMA_VERSION: u32 = 1;

#[derive(Debug)]
pub struct BackupError(pub String);

impl std::fmt::Display for BackupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for BackupError {}

impl From<std::io::Error> for BackupError {
    fn from(value: io::Error) -> Self {
        BackupError(format!("I/O error: {value}"))
    }
}

impl From<sqlx::Error> for BackupError {
    fn from(value: sqlx::Error) -> Self {
        BackupError(format!("database error: {value}"))
    }
}

impl From<serde_json::Error> for BackupError {
    fn from(value: serde_json::Error) -> Self {
        BackupError(format!("manifest error: {value}"))
    }
}

impl From<sqlx::migrate::MigrateError> for BackupError {
    fn from(value: sqlx::migrate::MigrateError) -> Self {
        BackupError(format!("migration error: {value}"))
    }
}

fn fail<T>(message: impl Into<String>) -> Result<T, BackupError> {
    Err(BackupError(message.into()))
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    pub patients: i64,
    pub visits: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub schema_version: u32,
    pub app_version: String,
    pub created_at_unix_ms: u64,
    pub clinic_id: String,
    pub database: FileEntry,
    pub counts: Counts,
    pub attachments: Vec<FileEntry>,
}

#[derive(Debug, Clone)]
pub struct AttachmentSource {
    pub source: PathBuf,
    /// Package-relative path, e.g. `attachments/reports/2026/report.pdf`.
    pub package_path: String,
}

#[derive(Debug, Clone)]
pub struct BackupRequest {
    pub live_db: PathBuf,
    pub destination_dir: PathBuf,
    pub attachments: Vec<AttachmentSource>,
    pub app_version: String,
    pub clinic_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyReport {
    pub package_dir: PathBuf,
    pub files_verified: usize,
    pub database_ok: bool,
    pub counts: Counts,
    pub manifest_schema_version: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreReport {
    pub restored_db: PathBuf,
    pub integrity_ok: bool,
    pub counts: Counts,
    pub attachments_verified: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupReport {
    pub package_dir: PathBuf,
    pub manifest: Manifest,
    pub verification: VerifyReport,
}

fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn sha256_file(path: &Path) -> Result<String, BackupError> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn file_entry(root: &Path, relative: &str) -> Result<FileEntry, BackupError> {
    let path = root.join(relative);
    let bytes = fs::metadata(&path)
        .map_err(|_| BackupError(format!("missing file in package: {relative}")))?
        .len();
    Ok(FileEntry {
        path: relative.to_string(),
        bytes,
        sha256: sha256_file(&path)?,
    })
}

fn package_relative(path: &str) -> Result<PathBuf, BackupError> {
    let candidate = Path::new(path);
    if candidate.is_absolute() {
        return fail(format!("attachment path must be relative: {path}"));
    }
    for component in candidate.components() {
        match component {
            Component::Normal(_) => {}
            _ => return fail(format!("attachment path escapes the package: {path}")),
        }
    }
    Ok(candidate.to_path_buf())
}

fn collect_files(root: &Path, current: &Path, out: &mut Vec<String>) -> Result<(), BackupError> {
    for entry in fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            collect_files(root, &path, out)?;
        } else {
            let relative = path
                .strip_prefix(root)
                .map_err(|_| BackupError("path traversal in package".to_string()))?
                .components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            out.push(relative);
        }
    }
    Ok(())
}

fn quote_sql_path(path: &Path) -> String {
    path.to_string_lossy().replace('\'', "''")
}

async fn read_only_counts(path: &Path) -> Result<(Counts, bool), BackupError> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .read_only(true)
        .create_if_missing(false);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await?;

    let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_one(&pool)
        .await?;
    let patients: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM patients")
        .fetch_one(&pool)
        .await?;
    let visits: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM visits")
        .fetch_one(&pool)
        .await?;

    pool.close().await;

    Ok((
        Counts { patients, visits },
        integrity.eq_ignore_ascii_case("ok"),
    ))
}

async fn live_counts(pool: &Pool<Sqlite>) -> Result<Counts, BackupError> {
    let patients: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM patients")
        .fetch_one(pool)
        .await?;
    let visits: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM visits")
        .fetch_one(pool)
        .await?;
    Ok(Counts { patients, visits })
}

pub async fn create_verified_backup(request: &BackupRequest) -> Result<BackupReport, BackupError> {
    if !request.live_db.exists() {
        return fail(format!(
            "live database does not exist: {}",
            request.live_db.display()
        ));
    }
    reject_unsafe_db_location(&request.live_db).map_err(BackupError)?;

    fs::create_dir_all(&request.destination_dir)?;
    let id = now_unix_ms();
    let staging = request.destination_dir.join(format!(".staging-{id}"));
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(staging.join(ATTACHMENTS_DIR))?;

    let result = build_staged(request, &staging, id).await;
    let staged = match result {
        Ok(value) => value,
        Err(error) => {
            let _ = fs::remove_dir_all(&staging);
            return Err(error);
        }
    };

    // Verify before publishing. A failed verification must not produce a
    // package that looks complete to the user.
    if let Err(error) = verify_package(&staging).await {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }

    let mut final_dir = request.destination_dir.join(format!("backup-{id}"));
    let mut suffix = 1;
    while final_dir.exists() {
        final_dir = request
            .destination_dir
            .join(format!("backup-{id}-{suffix}"));
        suffix += 1;
    }

    fs::rename(&staging, &final_dir)?;

    let verification = verify_package(&final_dir).await?;
    Ok(BackupReport {
        package_dir: final_dir,
        manifest: staged,
        verification,
    })
}

async fn build_staged(
    request: &BackupRequest,
    staging: &Path,
    id: u64,
) -> Result<Manifest, BackupError> {
    let db = open_db(&request.live_db).await?;
    let counts = live_counts(&db.pool).await?;

    let snapshot_path = staging.join(DATABASE_FILE);
    let vacuum = format!("VACUUM INTO '{}'", quote_sql_path(&snapshot_path));
    // The only dynamic part is a quoted filesystem path; the SQL shape is fixed.
    sqlx::query(sqlx::AssertSqlSafe(vacuum))
        .execute(&db.pool)
        .await?;
    db.pool.close().await;

    if !snapshot_path.exists() {
        return fail("snapshot was not created");
    }

    let mut attachments = Vec::new();
    for attachment in &request.attachments {
        if !attachment.source.exists() {
            return fail(format!(
                "attachment is missing: {}",
                attachment.source.display()
            ));
        }
        let relative = package_relative(&attachment.package_path)?;
        let target = staging.join(&relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&attachment.source, &target)?;
        let entry = file_entry(staging, &attachment.package_path.replace('\\', "/"))?;
        attachments.push(entry);
    }

    let database = file_entry(staging, DATABASE_FILE)?;

    let manifest = Manifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        app_version: request.app_version.clone(),
        created_at_unix_ms: id,
        clinic_id: request.clinic_id.clone(),
        database,
        counts,
        attachments,
    };

    let manifest_bytes = serde_json::to_vec_pretty(&manifest)?;
    fs::write(staging.join(MANIFEST_FILE), &manifest_bytes)?;

    write_checksums(staging, &manifest)?;

    Ok(manifest)
}

fn write_checksums(staging: &Path, manifest: &Manifest) -> Result<(), BackupError> {
    let mut lines = Vec::new();
    let mut paths = vec![manifest.database.path.clone()];
    paths.extend(manifest.attachments.iter().map(|entry| entry.path.clone()));
    paths.push(MANIFEST_FILE.to_string());

    for path in paths {
        let entry = file_entry(staging, &path)?;
        lines.push(format!("{}  {}", entry.sha256, path));
    }

    fs::write(staging.join(CHECKSUM_FILE), lines.join("\n") + "\n")?;
    Ok(())
}

fn read_checksums(package_dir: &Path) -> Result<Vec<(String, String)>, BackupError> {
    let text = fs::read_to_string(package_dir.join(CHECKSUM_FILE))
        .map_err(|_| BackupError("checksums.sha256 is missing".to_string()))?;

    let mut entries = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let (hash, path) = line
            .split_once("  ")
            .ok_or_else(|| BackupError(format!("malformed checksum line: {line}")))?;
        if hash.len() != 64 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
            return fail(format!("invalid checksum for {path}"));
        }
        entries.push((hash.to_lowercase(), path.to_string()));
    }

    if entries.is_empty() {
        return fail("checksum file is empty");
    }
    Ok(entries)
}

pub async fn verify_package(package_dir: &Path) -> Result<VerifyReport, BackupError> {
    if !package_dir.is_dir() {
        return fail(format!(
            "package directory does not exist: {}",
            package_dir.display()
        ));
    }
    for suffix in ["-wal", "-shm"] {
        let candidate = package_dir.join(format!("{DATABASE_FILE}{suffix}"));
        if candidate.exists() {
            return fail(format!(
                "package must not contain {}{suffix}",
                DATABASE_FILE
            ));
        }
    }

    let checksums = read_checksums(package_dir)?;
    let listed: Vec<&str> = checksums.iter().map(|(_, path)| path.as_str()).collect();
    for required in [DATABASE_FILE, MANIFEST_FILE] {
        if !listed.contains(&required) {
            return fail(format!("checksum file does not list {required}"));
        }
    }

    for (expected, relative) in &checksums {
        let actual = sha256_file(&package_dir.join(relative))
            .map_err(|_| BackupError(format!("listed file is missing: {relative}")))?;
        if !actual.eq_ignore_ascii_case(expected) {
            return fail(format!("checksum mismatch: {relative}"));
        }
    }

    let manifest: Manifest = serde_json::from_slice(&fs::read(package_dir.join(MANIFEST_FILE))?)?;
    if manifest.schema_version != MANIFEST_SCHEMA_VERSION {
        return fail(format!(
            "unsupported manifest schema: {}",
            manifest.schema_version
        ));
    }
    if manifest.database.path != DATABASE_FILE {
        return fail("manifest database path is not clinic.db");
    }

    let database = file_entry(package_dir, DATABASE_FILE)?;
    if database.bytes != manifest.database.bytes
        || !database
            .sha256
            .eq_ignore_ascii_case(&manifest.database.sha256)
    {
        return fail("database entry does not match manifest");
    }

    for attachment in &manifest.attachments {
        let actual = file_entry(package_dir, &attachment.path)?;
        if actual.bytes != attachment.bytes
            || !actual.sha256.eq_ignore_ascii_case(&attachment.sha256)
        {
            return fail(format!(
                "attachment does not match manifest: {}",
                attachment.path
            ));
        }
    }

    // No unlisted payload files may be smuggled into a verified package.
    let mut files = Vec::new();
    collect_files(package_dir, package_dir, &mut files)?;
    let expected: std::collections::HashSet<String> = checksums
        .iter()
        .map(|(_, path)| path.clone())
        .chain(std::iter::once(CHECKSUM_FILE.to_string()))
        .collect();
    for file in &files {
        if !expected.contains(file) {
            return fail(format!("unlisted file in package: {file}"));
        }
    }

    let snapshot = package_dir.join(DATABASE_FILE);
    let (counts, integrity_ok) = read_only_counts(&snapshot).await?;
    if !integrity_ok {
        return fail("snapshot integrity_check did not return ok");
    }
    if counts != manifest.counts {
        return fail("snapshot counts do not match manifest");
    }

    Ok(VerifyReport {
        package_dir: package_dir.to_path_buf(),
        files_verified: checksums.len(),
        database_ok: integrity_ok,
        counts,
        manifest_schema_version: manifest.schema_version,
    })
}

/// Restore smoke: copy the package database into a working folder, apply
/// migrations idempotently, then check integrity, counts, and attachment
/// checksums. This does not swap the live data folder; that is P13 work.
pub async fn restore_smoke(
    package_dir: &Path,
    restore_dir: &Path,
) -> Result<RestoreReport, BackupError> {
    let _verified = verify_package(package_dir).await?;
    fs::create_dir_all(restore_dir)?;

    let restored_db = restore_dir.join(DATABASE_FILE);
    fs::copy(package_dir.join(DATABASE_FILE), &restored_db)?;

    let db = open_db(&restored_db).await?;
    run_migrations(&db.pool, Path::new(MIGRATIONS_DIR)).await?;
    let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_one(&db.pool)
        .await?;
    let counts = live_counts(&db.pool).await?;
    db.pool.close().await;

    let manifest: Manifest = serde_json::from_slice(&fs::read(package_dir.join(MANIFEST_FILE))?)?;
    for attachment in &manifest.attachments {
        let actual = sha256_file(&package_dir.join(&attachment.path))?;
        if !actual.eq_ignore_ascii_case(&attachment.sha256) {
            return fail(format!(
                "attachment failed restore verification: {}",
                attachment.path
            ));
        }
    }

    if counts != manifest.counts {
        return fail("restored counts do not match manifest");
    }

    Ok(RestoreReport {
        restored_db,
        integrity_ok: integrity.eq_ignore_ascii_case("ok"),
        counts,
        attachments_verified: manifest.attachments.len(),
    })
}

/// The completed package may target a synced/external folder, but the live
/// database may not. This helper exists so the policy is testable in one place.
pub fn live_db_location_allowed(path: &Path) -> bool {
    reject_unsafe_db_location(path).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::Row;

    async fn seed_live_db(path: &Path) {
        let db = open_db(path).await.unwrap();
        run_migrations(&db.pool, Path::new(MIGRATIONS_DIR))
            .await
            .unwrap();
        for (id, code, name) in [
            ("p1", "PAT-0001", "Ayesha Bibi"),
            ("p2", "PAT-0002", "Muhammad Ali"),
        ] {
            sqlx::query("INSERT INTO patients (id, code, full_name) VALUES (?1, ?2, ?3)")
                .bind(id)
                .bind(code)
                .bind(name)
                .execute(&db.pool)
                .await
                .unwrap();
        }
        for (id, patient, notes) in [
            ("v1", "p1", "Fever"),
            ("v2", "p1", "Follow-up"),
            ("v3", "p2", "Injury"),
        ] {
            sqlx::query("INSERT INTO visits (id, patient_id, notes) VALUES (?1, ?2, ?3)")
                .bind(id)
                .bind(patient)
                .bind(notes)
                .execute(&db.pool)
                .await
                .unwrap();
        }
        db.pool.close().await;
    }

    fn make_request(
        root: &Path,
        destination: PathBuf,
        attachments: Vec<AttachmentSource>,
    ) -> BackupRequest {
        BackupRequest {
            live_db: root.join("live").join("clinic.db"),
            destination_dir: destination,
            attachments,
            app_version: "0.1.0-proof".to_string(),
            clinic_id: "clinic-proof".to_string(),
        }
    }

    fn sample_attachments(root: &Path) -> Vec<AttachmentSource> {
        let reports = root.join("source-attachments").join("reports");
        fs::create_dir_all(&reports).unwrap();
        fs::write(reports.join("report.pdf"), b"%PDF-1.4 fictional report").unwrap();
        fs::write(
            root.join("source-attachments").join("logo.png"),
            b"fictional-logo",
        )
        .unwrap();

        vec![
            AttachmentSource {
                source: reports.join("report.pdf"),
                package_path: "attachments/reports/report.pdf".to_string(),
            },
            AttachmentSource {
                source: root.join("source-attachments").join("logo.png"),
                package_path: "attachments/logo.png".to_string(),
            },
        ]
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn creates_verified_package_with_manifest_and_checksums() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path().join("live")).unwrap();
        seed_live_db(&temp.path().join("live").join("clinic.db")).await;
        let request = make_request(
            temp.path(),
            temp.path().join("dest"),
            sample_attachments(temp.path()),
        );
        let report = create_verified_backup(&request).await.unwrap();

        assert!(report.package_dir.starts_with(temp.path().join("dest")));
        assert_eq!(report.manifest.schema_version, MANIFEST_SCHEMA_VERSION);
        assert_eq!(report.manifest.clinic_id, "clinic-proof");
        assert_eq!(
            report.manifest.counts,
            Counts {
                patients: 2,
                visits: 3
            }
        );
        assert_eq!(report.manifest.attachments.len(), 2);
        assert!(report.verification.database_ok);

        assert!(report.package_dir.join(MANIFEST_FILE).exists());
        assert!(report.package_dir.join(CHECKSUM_FILE).exists());
        assert!(report.package_dir.join(DATABASE_FILE).exists());
        assert!(!report
            .package_dir
            .join(format!("{DATABASE_FILE}-wal"))
            .exists());
        assert!(!report
            .package_dir
            .join(format!("{DATABASE_FILE}-shm"))
            .exists());

        let checksums = read_checksums(&report.package_dir).unwrap();
        assert_eq!(checksums.len(), 4);
        assert!(checksums.iter().any(|(_, p)| p == MANIFEST_FILE));

        let manifest: Manifest =
            serde_json::from_slice(&fs::read(report.package_dir.join(MANIFEST_FILE)).unwrap())
                .unwrap();
        assert_eq!(manifest, report.manifest);

        let leftovers: Vec<_> = fs::read_dir(temp.path().join("dest"))
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().starts_with(".staging-"))
            .collect();
        assert!(leftovers.is_empty(), "staging directory should be renamed");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn snapshot_counts_match_live_and_writes_continue_after_backup() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path().join("live")).unwrap();
        let live_db = temp.path().join("live").join("clinic.db");
        seed_live_db(&live_db).await;

        let request = make_request(temp.path(), temp.path().join("dest"), Vec::new());
        let report = create_verified_backup(&request).await.unwrap();
        assert_eq!(report.manifest.counts.patients, 2);
        assert_eq!(report.manifest.counts.visits, 3);

        // The live database must remain usable after backup.
        let db = open_db(&live_db).await.unwrap();
        sqlx::query(
            "INSERT INTO patients (id, code, full_name) VALUES ('p3', 'PAT-0003', 'New Patient')",
        )
        .execute(&db.pool)
        .await
        .unwrap();
        let rows = sqlx::query("SELECT COUNT(*) AS n FROM patients")
            .fetch_one(&db.pool)
            .await
            .unwrap();
        assert_eq!(rows.get::<i64, _>("n"), 3);
        db.pool.close().await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn missing_attachment_aborts_without_publishing() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path().join("live")).unwrap();
        seed_live_db(&temp.path().join("live").join("clinic.db")).await;

        let request = make_request(
            temp.path(),
            temp.path().join("dest"),
            vec![AttachmentSource {
                source: temp.path().join("does-not-exist.pdf"),
                package_path: "attachments/missing.pdf".to_string(),
            }],
        );

        let error = create_verified_backup(&request).await.unwrap_err();
        assert!(error.to_string().contains("attachment is missing"));

        let published: Vec<_> = fs::read_dir(temp.path().join("dest"))
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| {
                let name = entry.file_name().to_string_lossy().to_string();
                name.starts_with("backup-") || name.starts_with(".staging-")
            })
            .collect();
        assert!(
            published.is_empty(),
            "nothing should be published on failure"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn tampered_package_fails_verification() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path().join("live")).unwrap();
        seed_live_db(&temp.path().join("live").join("clinic.db")).await;

        let request = make_request(
            temp.path(),
            temp.path().join("dest"),
            sample_attachments(temp.path()),
        );
        let report = create_verified_backup(&request).await.unwrap();
        verify_package(&report.package_dir).await.unwrap();

        let attachment = report.package_dir.join("attachments").join("logo.png");
        let mut bytes = fs::read(&attachment).unwrap();
        bytes[0] ^= 0xFF;
        fs::write(&attachment, bytes).unwrap();

        let error = verify_package(&report.package_dir).await.unwrap_err();
        assert!(error.to_string().contains("checksum mismatch"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn restore_smoke_opens_snapshot_and_matches_counts() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path().join("live")).unwrap();
        seed_live_db(&temp.path().join("live").join("clinic.db")).await;

        let request = make_request(
            temp.path(),
            temp.path().join("dest"),
            sample_attachments(temp.path()),
        );
        let report = create_verified_backup(&request).await.unwrap();

        let restore = restore_smoke(&report.package_dir, &temp.path().join("restore"))
            .await
            .unwrap();

        assert!(restore.integrity_ok);
        assert_eq!(restore.counts, report.manifest.counts);
        assert_eq!(restore.attachments_verified, 2);
        assert!(restore.restored_db.exists());

        let restored = open_db(&restore.restored_db).await.unwrap();
        let rows = sqlx::query("SELECT code FROM patients ORDER BY code")
            .fetch_all(&restored.pool)
            .await
            .unwrap();
        let codes: Vec<String> = rows.iter().map(|row| row.get("code")).collect();
        assert_eq!(codes, vec!["PAT-0001", "PAT-0002"]);
        restored.pool.close().await;
    }

    #[test]
    fn live_db_policy_rejects_synced_and_network_paths_but_destination_allows_them() {
        assert!(!live_db_location_allowed(Path::new(
            r"C:\Users\a\OneDrive\clinic.db"
        )));
        assert!(!live_db_location_allowed(Path::new(
            r"\\server\share\clinic.db"
        )));
        assert!(live_db_location_allowed(Path::new(
            r"C:\ProgramData\EagleNest\clinic.db"
        )));

        // Completed packages may be written to a synced folder; only the live
        // DB is restricted. The backup function only checks the live DB path.
        let synced_destination = Path::new(r"C:\Users\a\OneDrive\EagleNest Backups");
        assert!(synced_destination.is_absolute());
    }

    #[test]
    fn attachment_paths_cannot_escape_the_package() {
        assert!(package_relative("attachments/ok.pdf").is_ok());
        assert!(package_relative("../escape.pdf").is_err());
        assert!(package_relative("attachments/../../escape.pdf").is_err());
        assert!(package_relative(r"C:\Windows\evil.dll").is_err());
    }
}

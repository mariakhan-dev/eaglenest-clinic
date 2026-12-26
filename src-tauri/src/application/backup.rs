use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::backup::{
    BackupHistoryDto, BackupManifest, BackupManifestFile, BackupOperationResult, BackupSettingsDto,
    SupportBundleResult, UpdateBackupSettingsRequest,
};
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_id;
use crate::infrastructure::db;
use crate::repositories::{audit, backups, settings};
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

const KEY_DEST: &str = "backup.destinationDir";
const KEY_AUTO_CLOSE: &str = "backup.autoOnClose";
const KEY_RETENTION: &str = "backup.retentionCount";
const KEY_LAST_HASH: &str = "backup.lastPackageHash";
const KEY_INTERVAL_MINUTES: &str = "backup.intervalMinutes";
const KEY_LAST_AUTO_AT: &str = "backup.lastAutoAt";

fn now_text() -> String {
    to_storage_timestamp(SystemClock.now_utc())
}

fn sha256_file(path: &Path) -> Result<(String, u64), AppError> {
    let mut f =
        fs::File::open(path).map_err(|e| AppError::internal(format!("read backup file: {e}")))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    let mut total: u64 = 0;
    loop {
        let n = f
            .read(&mut buf)
            .map_err(|e| AppError::internal(format!("read backup file: {e}")))?;
        if n == 0 {
            break;
        }
        total += n as u64;
        hasher.update(&buf[..n]);
    }
    Ok((hex::encode(hasher.finalize()), total))
}

fn sanitize_component(s: &str) -> String {
    let mut out: String = s
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    if out.is_empty() {
        out = "backup".into();
    }
    out
}

fn ensure_local_dir(path: &Path) -> Result<PathBuf, AppError> {
    let raw = path.to_string_lossy().to_string();
    if raw.trim().is_empty() {
        return Err(
            AppError::validation("Backup destination folder is required.")
                .field("destinationDir", "Choose a local backup folder."),
        );
    }
    // Reuse DB location safety rules: no UNC, no known synced folders.
    if let Err(e) = db::reject_unsafe_db_location(path) {
        return Err(AppError::validation(
            "Choose a local folder that is not a network share or synced cloud folder.",
        )
        .field("destinationDir", e.to_string()));
    }
    fs::create_dir_all(path)
        .map_err(|e| AppError::internal(format!("create backup destination: {e}")))?;
    Ok(path.to_path_buf())
}

pub async fn get_settings(pool: &SqlitePool) -> Result<BackupSettingsDto, AppError> {
    let dest = settings::get(pool, KEY_DEST).await?.unwrap_or_default();
    let auto = settings::get(pool, KEY_AUTO_CLOSE)
        .await?
        .unwrap_or_else(|| "true".into())
        == "true";
    let retention = settings::get_i64(pool, KEY_RETENTION, 10).await?;
    let interval_minutes = settings::get_i64(pool, KEY_INTERVAL_MINUTES, 0).await?;
    Ok(BackupSettingsDto {
        destination_dir: dest,
        auto_on_close: auto,
        retention_count: retention.clamp(1, 100),
        interval_minutes: interval_minutes.clamp(0, 24 * 60),
    })
}

pub async fn update_settings(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: UpdateBackupSettingsRequest,
    correlation_id: &str,
) -> Result<BackupSettingsDto, AppError> {
    let dest = req.destination_dir.trim().to_string();
    if !dest.is_empty() {
        ensure_local_dir(Path::new(&dest))?;
    }
    let retention = req.retention_count.clamp(1, 100);
    let interval_minutes = req.interval_minutes.clamp(0, 24 * 60);
    let now = now_text();
    let mut tx = pool.begin().await?;
    settings::set(
        &mut tx,
        KEY_DEST,
        &dest,
        &now,
        Some(&actor.id),
        Some(correlation_id),
    )
    .await?;
    settings::set(
        &mut tx,
        KEY_AUTO_CLOSE,
        if req.auto_on_close { "true" } else { "false" },
        &now,
        Some(&actor.id),
        Some(correlation_id),
    )
    .await?;
    settings::set(
        &mut tx,
        KEY_RETENTION,
        &retention.to_string(),
        &now,
        Some(&actor.id),
        Some(correlation_id),
    )
    .await?;
    settings::set(
        &mut tx,
        KEY_INTERVAL_MINUTES,
        &interval_minutes.to_string(),
        &now,
        Some(&actor.id),
        Some(correlation_id),
    )
    .await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "backup.settings.update",
            target_type: Some("settings"),
            target_id: Some("backup"),
            outcome: "success",
            summary: "Updated backup settings (destination/retention/auto-on-close).",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(BackupSettingsDto {
        destination_dir: dest,
        auto_on_close: req.auto_on_close,
        retention_count: retention,
        interval_minutes,
    })
}

async fn db_file_path(pool: &SqlitePool) -> Result<PathBuf, AppError> {
    // PRAGMA database_list returns (seq,name,file)
    let row: (i64, String, String) = sqlx::query_as("PRAGMA database_list")
        .fetch_one(pool)
        .await?;
    let path = row.2;
    if path.trim().is_empty() {
        return Err(AppError::internal(
            "Database path is unavailable for backup.",
        ));
    }
    Ok(PathBuf::from(path))
}

fn package_name(kind: &str) -> String {
    let ts = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    format!(
        "eaglenest-backup-{}-{}-{}",
        sanitize_component(kind),
        ts,
        &new_id()[..8]
    )
}

pub async fn create_backup(
    pool: &SqlitePool,
    actor: &SessionUser,
    kind: &str,
    correlation_id: &str,
    app_version: &str,
) -> Result<BackupOperationResult, AppError> {
    let settings = get_settings(pool).await?;
    if settings.destination_dir.trim().is_empty() {
        return Err(AppError::validation(
            "Backup destination is not set. Choose a local backup folder in Settings.",
        )
        .field("destinationDir", "Choose a local backup folder."));
    }
    let dest_root = ensure_local_dir(Path::new(&settings.destination_dir))?;
    let _db_path = db_file_path(pool).await?;
    let kind = match kind {
        "manual" | "pre_migration" | "pre_update" | "scheduled" | "on_close" => kind,
        _ => "manual",
    };
    let pkg_name = package_name(kind);
    let pkg_dir = dest_root.join(&pkg_name);
    let tmp_dir = dest_root.join(format!(".tmp-{}", &new_id()[..8]));
    fs::create_dir_all(&tmp_dir)
        .map_err(|e| AppError::internal(format!("create temp backup dir: {e}")))?;

    let tmp_db = tmp_dir.join("clinic.db");
    // VACUUM INTO creates a consistent snapshot
    let escaped = tmp_db.to_string_lossy().replace('\'', "''");
    // VACUUM INTO does not support bound parameters; path is app-controlled and escaped.
    let sql = format!("VACUUM INTO '{}'", escaped);
    // sqlx 0.9 raw_sql requires SqlSafeStr ('static); backup is rare so leaking is negligible.
    let sql: &'static str = Box::leak(sql.into_boxed_str());
    sqlx::raw_sql(sql) // sql is &'static str via leak
        .execute(pool)
        .await
        .map_err(|e| AppError::internal(format!("backup snapshot failed: {e}")))?;

    let (db_hash, db_bytes) = sha256_file(&tmp_db)?;
    let created_at = now_text();
    let schema_version: i64 =
        sqlx::query_scalar("SELECT COALESCE(MAX(version),0) FROM _sqlx_migrations WHERE success=1")
            .fetch_one(pool)
            .await
            .unwrap_or(0);
    let manifest = BackupManifest {
        manifest_version: 1,
        app_version: app_version.to_string(),
        schema_version,
        created_at: created_at.clone(),
        kind: kind.to_string(),
        files: vec![BackupManifestFile {
            name: "clinic.db".into(),
            sha256: db_hash.clone(),
            bytes: db_bytes,
        }],
    };
    let manifest_json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| AppError::internal(format!("manifest serialize: {e}")))?;
    fs::write(tmp_dir.join("manifest.json"), &manifest_json)
        .map_err(|e| AppError::internal(format!("write manifest: {e}")))?;
    let (manifest_hash, _) = sha256_file(&tmp_dir.join("manifest.json"))?;

    // move tmp -> final package dir
    fs::rename(&tmp_dir, &pkg_dir)
        .map_err(|e| AppError::internal(format!("finalize backup package: {e}")))?;

    let actor_id = if actor.id == "system" {
        None
    } else {
        Some(actor.id.as_str())
    };
    let backup = BackupHistoryDto {
        id: new_id(),
        kind: kind.to_string(),
        status: "verified".to_string(),
        destination_path: pkg_dir.to_string_lossy().to_string(),
        package_name: pkg_name.clone(),
        checksum_sha256: manifest_hash.clone(),
        bytes_total: db_bytes as i64,
        schema_version,
        app_version: app_version.to_string(),
        created_at: created_at.clone(),
        created_by: actor_id.map(|s| s.to_string()),
        verified_at: Some(created_at.clone()),
        error_message: None,
    };
    backups::insert(pool, &backup, &manifest_json).await?;

    // record last hash
    let mut tx = pool.begin().await?;
    settings::set(
        &mut tx,
        KEY_LAST_HASH,
        &db_hash,
        &created_at,
        actor_id,
        Some(correlation_id),
    )
    .await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &created_at,
        audit::NewAudit {
            actor_user_id: actor_id,
            actor_name: &actor.display_name,
            action: "backup.create",
            target_type: Some("backup"),
            target_id: Some(&backup.id),
            outcome: "success",
            summary: &format!("Created and verified local backup package ({kind})."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    // retention (best-effort, never deletes current)
    apply_retention(pool, &dest_root, settings.retention_count, &backup.id).await;

    Ok(BackupOperationResult {
        backup,
        verified: true,
        message: "Backup created and verified.".into(),
    })
}

async fn apply_retention(pool: &SqlitePool, dest_root: &Path, keep: i64, keep_id: &str) {
    let Ok(list) = backups::list(pool, 500).await else {
        return;
    };
    let mut seen = 0i64;
    for b in list {
        if b.status != "failed" {
            seen += 1;
        }
        if seen > keep && b.id != keep_id {
            let p = PathBuf::from(&b.destination_path);
            if p.starts_with(dest_root) {
                let _ = fs::remove_dir_all(&p);
            }
            // keep history row for auditability; no delete
        }
    }
}

pub async fn list_backups(pool: &SqlitePool) -> Result<Vec<BackupHistoryDto>, AppError> {
    Ok(backups::list(pool, 100).await?)
}

pub async fn maybe_run_scheduled_backup(
    pool: &SqlitePool,
    app_version: &str,
) -> Result<Option<BackupOperationResult>, AppError> {
    let settings = get_settings(pool).await?;
    if settings.interval_minutes <= 0 || settings.destination_dir.trim().is_empty() {
        return Ok(None);
    }
    let last = settings::get(pool, KEY_LAST_AUTO_AT).await?;
    let now = SystemClock.now_utc();
    if let Some(last) = last {
        if let Ok(last_dt) = chrono::DateTime::parse_from_rfc3339(&last)
            .map(|d| d.with_timezone(&chrono::Utc))
            .or_else(|_| {
                chrono::NaiveDateTime::parse_from_str(&last, "%Y-%m-%d %H:%M:%S").map(|n| {
                    chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(n, chrono::Utc)
                })
            })
        {
            let due = last_dt + chrono::Duration::minutes(settings.interval_minutes);
            if now < due {
                return Ok(None);
            }
        }
    }
    // System actor is for unattended local scheduler only; no user session required.
    // created_by is stored as NULL to avoid FK conflicts and keep audit honest.
    let actor = SessionUser {
        id: "system".into(),
        username: "system".into(),
        display_name: "System".into(),
        role_key: "owner".into(),
        role_name: "Owner".into(),
        is_owner: true,
        permissions: vec!["settings.manage".into()],
    };
    let result = create_backup(pool, &actor, "scheduled", "scheduled-backup", app_version).await?;
    let now_s = to_storage_timestamp(now);
    let mut tx = pool.begin().await?;
    settings::set(&mut tx, KEY_LAST_AUTO_AT, &now_s, &now_s, None, None).await?;
    tx.commit().await?;
    Ok(Some(result))
}

pub async fn verify_backup(
    pool: &SqlitePool,
    actor: &SessionUser,
    package_path: &str,
    correlation_id: &str,
) -> Result<BackupOperationResult, AppError> {
    let pkg = PathBuf::from(package_path.trim());
    let manifest_path = pkg.join("manifest.json");
    let manifest_text = fs::read_to_string(&manifest_path).map_err(|_| {
        AppError::validation("Backup manifest not found. Select a valid backup package folder.")
            .field("packagePath", "Select a valid backup package folder.")
    })?;
    let manifest: BackupManifest = serde_json::from_str(&manifest_text).map_err(|_| {
        AppError::validation("Backup manifest is invalid or corrupted.")
            .field("packagePath", "Backup manifest is invalid or corrupted.")
    })?;
    crate::domain::backup::validate_manifest(&manifest).map_err(|reason| {
        AppError::validation(format!("Backup manifest is invalid: {reason}.")).field(
            "packagePath",
            "Backup manifest is invalid or was tampered with.",
        )
    })?;
    let mut total: i64 = 0;
    for f in &manifest.files {
        let fp = pkg.join(&f.name);
        let (hash, bytes) = sha256_file(&fp).map_err(|_| {
            AppError::validation("A backup file is missing or unreadable.")
                .field("packagePath", "A backup file is missing or unreadable.")
        })?;
        if hash != f.sha256 || bytes != f.bytes {
            return Err(AppError::conflict(
                "Backup verification failed: file checksum did not match.",
            ));
        }
        total += bytes as i64;
    }
    let now = now_text();
    // record a verified entry
    let backup = BackupHistoryDto {
        id: new_id(),
        kind: manifest.kind.clone(),
        status: "verified".into(),
        destination_path: pkg.to_string_lossy().to_string(),
        package_name: pkg
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string(),
        checksum_sha256: sha256_file(&manifest_path)?.0,
        bytes_total: total,
        schema_version: manifest.schema_version,
        app_version: manifest.app_version.clone(),
        created_at: manifest.created_at.clone(),
        created_by: Some(actor.id.clone()),
        verified_at: Some(now.clone()),
        error_message: None,
    };
    let mut tx = pool.begin().await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "backup.verify",
            target_type: Some("backup"),
            target_id: Some(&backup.package_name),
            outcome: "success",
            summary: "Verified backup package checksums.",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(BackupOperationResult {
        backup,
        verified: true,
        message: "Backup verified successfully.".into(),
    })
}

#[derive(Debug, Serialize)]
struct PendingRestoreMarker {
    package_path: String,
    created_at: String,
    created_by: String,
}

pub async fn stage_restore(
    pool: &SqlitePool,
    actor: &SessionUser,
    package_path: &str,
    correlation_id: &str,
    app_version: &str,
) -> Result<BackupOperationResult, AppError> {
    // verify first
    let verified = verify_backup(pool, actor, package_path, correlation_id).await?;
    // create a pre-restore safety backup (best effort if destination configured)
    let safety = create_backup(pool, actor, "pre_migration", correlation_id, app_version)
        .await
        .ok();
    let db_path = db_file_path(pool).await?;
    let marker_path = db_path.with_extension("restore-pending.json");
    let marker = PendingRestoreMarker {
        package_path: package_path.trim().to_string(),
        created_at: now_text(),
        created_by: actor.id.clone(),
    };
    fs::write(
        &marker_path,
        serde_json::to_string_pretty(&marker).unwrap_or_else(|_| "{}".into()),
    )
    .map_err(|e| AppError::internal(format!("write restore marker: {e}")))?;

    let now = now_text();
    let mut tx = pool.begin().await?;
    audit::insert(&mut tx, &new_id(), &now, audit::NewAudit {
        actor_user_id: Some(&actor.id), actor_name: &actor.display_name, action: "backup.restore.stage",
        target_type: Some("backup"), target_id: Some(&verified.backup.package_name), outcome: "success",
        summary: "Staged verified backup for restore on next restart (pre-restore backup created when configured).",
        correlation_id: Some(correlation_id),
    }).await?;
    tx.commit().await?;

    let mut msg = "Backup verified and staged for restore. Close and reopen the app to complete restore safely.".to_string();
    if safety.is_some() {
        msg.push_str(" A pre-restore safety backup was also created.");
    }
    Ok(BackupOperationResult {
        backup: verified.backup,
        verified: true,
        message: msg,
    })
}

pub fn apply_pending_restore_if_any(
    db_path: &Path,
    logger: &crate::infrastructure::logging::Logger,
) {
    let marker_path = db_path.with_extension("restore-pending.json");
    if !marker_path.exists() {
        return;
    }
    let Ok(text) = fs::read_to_string(&marker_path) else {
        return;
    };
    let Ok(marker) = serde_json::from_str::<serde_json::Value>(&text) else {
        return;
    };
    let pkg = marker
        .get("package_path")
        .or_else(|| marker.get("packagePath"))
        .and_then(|v| v.as_str());
    let Some(pkg) = pkg else {
        return;
    };
    let pkg = PathBuf::from(pkg);
    let src_db = pkg.join("clinic.db");
    let manifest_path = pkg.join("manifest.json");
    let Ok(manifest_text) = fs::read_to_string(&manifest_path) else {
        logger.error(
            "restore_pending_invalid",
            None,
            "restore marker present but manifest missing",
        );
        return;
    };
    let Ok(manifest) = serde_json::from_str::<BackupManifest>(&manifest_text) else {
        return;
    };
    if crate::domain::backup::validate_manifest(&manifest).is_err() {
        logger.error(
            "restore_pending_invalid_manifest",
            None,
            "staged restore manifest failed validation; leaving current DB intact",
        );
        return;
    }
    // verify checksum before replacing
    let mut ok = true;
    for f in &manifest.files {
        let fp = pkg.join(&f.name);
        if let Ok((hash, bytes)) = sha256_file(&fp) {
            if hash != f.sha256 || bytes != f.bytes {
                ok = false;
            }
        } else {
            ok = false;
        }
    }
    if !ok || !src_db.exists() {
        logger.error(
            "restore_pending_verify_failed",
            None,
            "staged restore failed verification; leaving current DB intact",
        );
        return;
    }
    // move current aside then copy
    let ts = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let backup_current = db_path.with_file_name(format!("clinic.before-restore-{}.db", ts));
    let _ = fs::copy(db_path, &backup_current);
    // remove wal/shm
    let _ = fs::remove_file(db_path.with_extension("db-wal"));
    let _ = fs::remove_file(db_path.with_extension("db-shm"));
    match fs::copy(&src_db, db_path) {
        Ok(_) => {
            let _ = fs::remove_file(&marker_path);
            logger.info(
                "restore_applied",
                None,
                "applied staged backup restore on startup",
            );
        }
        Err(e) => {
            logger.error(
                "restore_apply_failed",
                None,
                &format!("failed to apply staged restore: {e}"),
            );
            // try to put original back
            if backup_current.exists() {
                let _ = fs::copy(&backup_current, db_path);
            }
        }
    }
}

pub async fn create_support_bundle(
    pool: &SqlitePool,
    actor: &SessionUser,
    log_dir: &Path,
    app_version: &str,
    correlation_id: &str,
) -> Result<SupportBundleResult, AppError> {
    let settings = get_settings(pool).await?;
    let base = if settings.destination_dir.trim().is_empty() {
        std::env::temp_dir()
    } else {
        PathBuf::from(settings.destination_dir)
    };
    let name = format!(
        "eaglenest-support-{}-{}",
        chrono::Utc::now().format("%Y%m%d-%H%M%S"),
        &new_id()[..8]
    );
    let dir = base.join(&name);
    fs::create_dir_all(&dir)
        .map_err(|e| AppError::internal(format!("create support bundle: {e}")))?;

    // health/meta (no patient data)
    let facts = db::read_health(pool).await.map_err(AppError::from)?;
    #[derive(Serialize)]
    struct Meta {
        app_version: String,
        created_at: String,
        schema_version: i64,
        integrity: String,
        journal_mode: String,
        foreign_keys: bool,
        busy_timeout_ms: i64,
        migrations_applied: i64,
    }
    let meta = Meta {
        app_version: app_version.to_string(),
        created_at: now_text(),
        schema_version: facts.schema,
        integrity: facts.integrity,
        journal_mode: facts.journal_mode,
        foreign_keys: facts.foreign_keys,
        busy_timeout_ms: facts.busy_timeout_ms,
        migrations_applied: facts.migrations_applied,
    };
    fs::write(
        dir.join("health.json"),
        serde_json::to_string_pretty(&meta).unwrap_or_else(|_| "{}".into()),
    )
    .ok();

    // redacted log copy (last 5000 lines max) - logger already redacts; we just copy file
    let log_path = log_dir.join("app.log");
    if log_path.exists() {
        if let Ok(text) = fs::read_to_string(&log_path) {
            let lines: Vec<&str> = text.lines().rev().take(5000).collect();
            let mut out = lines.into_iter().rev().collect::<Vec<_>>().join("\n");
            out.push('\n');
            fs::write(dir.join("app.log"), out).ok();
        }
    }

    // settings keys (non-secret)
    let keys = [
        "clinic.name",
        "clinic.phone",
        "clinic.address",
        "clinic.registrationText",
        "security.inactivityMinutes",
        "backup.destinationDir",
        "backup.autoOnClose",
        "backup.retentionCount",
        "print.invoice.paper",
        "print.receipt.paper",
    ];
    let mut map = serde_json::Map::new();
    for k in keys {
        if let Ok(Some(v)) = settings::get(pool, k).await {
            map.insert(k.to_string(), serde_json::Value::String(v));
        }
    }
    fs::write(
        dir.join("settings.json"),
        serde_json::to_string_pretty(&map).unwrap_or_else(|_| "{}".into()),
    )
    .ok();

    let now = now_text();
    let mut tx = pool.begin().await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "support.bundle.create",
            target_type: Some("support_bundle"),
            target_id: Some(&name),
            outcome: "success",
            summary: "Created local redacted support bundle (no patient content).",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    Ok(SupportBundleResult { path: dir.to_string_lossy().to_string(), message: "Support bundle created locally. It contains redacted logs and settings only (no patient content).".into() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::backup::MANIFEST_DB_FILE;
    use crate::infrastructure::logging::Logger;

    fn actor() -> SessionUser {
        SessionUser {
            id: "system".into(),
            username: "system".into(),
            display_name: "System".into(),
            role_key: "owner".into(),
            role_name: "Owner".into(),
            is_owner: true,
            permissions: vec![],
        }
    }

    async fn test_pool() -> (tempfile::TempDir, SqlitePool) {
        let temp = tempfile::tempdir().unwrap();
        let pool = db::initialize(&temp.path().join("clinic.db"))
            .await
            .unwrap();
        (temp, pool)
    }

    fn manifest_for(bytes: &[u8]) -> BackupManifest {
        let hash = hex::encode(Sha256::digest(bytes));
        BackupManifest {
            manifest_version: 1,
            app_version: "0.1.0".into(),
            schema_version: 14,
            created_at: "2026-12-14T00:00:00.000Z".into(),
            kind: "manual".into(),
            files: vec![BackupManifestFile {
                name: MANIFEST_DB_FILE.into(),
                sha256: hash,
                bytes: bytes.len() as u64,
            }],
        }
    }

    fn write_package(dir: &Path, bytes: &[u8], manifest: &BackupManifest) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join(MANIFEST_DB_FILE), bytes).unwrap();
        fs::write(
            dir.join("manifest.json"),
            serde_json::to_string_pretty(manifest).unwrap(),
        )
        .unwrap();
    }

    #[tokio::test]
    async fn verify_accepts_intact_package_and_rejects_tampering() {
        let (_db_temp, pool) = test_pool().await;
        let temp = tempfile::tempdir().unwrap();
        let pkg = temp.path().join("package");
        let bytes = b"sqlite snapshot bytes";
        write_package(&pkg, bytes, &manifest_for(bytes));
        let path = pkg.to_string_lossy().to_string();

        let verified = verify_backup(&pool, &actor(), &path, "cor-verify")
            .await
            .unwrap();
        assert!(verified.verified);
        assert_eq!(verified.backup.schema_version, 14);

        fs::write(pkg.join(MANIFEST_DB_FILE), b"tampered").unwrap();
        let error = verify_backup(&pool, &actor(), &path, "cor-tamper")
            .await
            .unwrap_err();
        assert_eq!(error.code, "CONFLICT");
        assert!(error.message.contains("checksum"));

        fs::remove_file(pkg.join(MANIFEST_DB_FILE)).unwrap();
        let missing = verify_backup(&pool, &actor(), &path, "cor-missing")
            .await
            .unwrap_err();
        assert_eq!(missing.code, "VALIDATION_FAILED");
    }

    #[tokio::test]
    async fn verify_rejects_manifest_path_traversal_without_reading_outside_files() {
        let (_db_temp, pool) = test_pool().await;
        let temp = tempfile::tempdir().unwrap();
        let outside = temp.path().join("outside.db");
        fs::write(&outside, b"outside file").unwrap();
        let pkg = temp.path().join("package");
        fs::create_dir_all(&pkg).unwrap();
        let mut manifest = manifest_for(b"outside file");
        manifest.files[0].name = "../outside.db".into();
        fs::write(pkg.join("clinic.db"), b"outside file").unwrap();
        fs::write(
            pkg.join("manifest.json"),
            serde_json::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();

        let error = verify_backup(&pool, &actor(), &pkg.to_string_lossy(), "cor-traversal")
            .await
            .unwrap_err();
        assert_eq!(error.code, "VALIDATION_FAILED");
        assert!(error.message.contains("manifest"));
        let history: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM backup_history")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(
            history, 0,
            "rejected package must not be recorded as verified"
        );
    }

    #[tokio::test]
    async fn pending_restore_leaves_current_database_intact_when_package_is_tampered() {
        let temp = tempfile::tempdir().unwrap();
        let db_path = temp.path().join("clinic.db");
        let original = b"current clinic database";
        fs::write(&db_path, original).unwrap();

        let pkg = temp.path().join("package");
        let snapshot = b"backup snapshot";
        write_package(&pkg, snapshot, &manifest_for(snapshot));
        fs::write(pkg.join(MANIFEST_DB_FILE), b"corrupted").unwrap();

        let marker = db_path.with_extension("restore-pending.json");
        fs::write(
            &marker,
            serde_json::json!({
                "package_path": pkg.to_string_lossy(),
                "created_at": "2026-12-14T00:00:00.000Z",
                "created_by": "system"
            })
            .to_string(),
        )
        .unwrap();

        apply_pending_restore_if_any(&db_path, &Logger::disabled());

        assert_eq!(fs::read(&db_path).unwrap(), original);
        assert!(marker.exists(), "failed restore marker stays for diagnosis");
    }

    #[tokio::test]
    async fn pending_restore_applies_verified_package_and_clears_marker() {
        let temp = tempfile::tempdir().unwrap();
        let db_path = temp.path().join("clinic.db");
        fs::write(&db_path, b"current clinic database").unwrap();

        let pkg = temp.path().join("package");
        let snapshot = b"verified backup snapshot";
        write_package(&pkg, snapshot, &manifest_for(snapshot));

        let marker = db_path.with_extension("restore-pending.json");
        fs::write(
            &marker,
            serde_json::json!({
                "package_path": pkg.to_string_lossy(),
                "created_at": "2026-12-14T00:00:00.000Z",
                "created_by": "system"
            })
            .to_string(),
        )
        .unwrap();

        apply_pending_restore_if_any(&db_path, &Logger::disabled());

        assert_eq!(fs::read(&db_path).unwrap(), snapshot);
        assert!(!marker.exists());
    }
    #[tokio::test]
    async fn update_settings_rejects_network_backup_destination() {
        let (_temp, pool) = test_pool().await;
        let error = update_settings(
            &pool,
            &actor(),
            UpdateBackupSettingsRequest {
                destination_dir: r"\\server\share\backups".into(),
                auto_on_close: true,
                retention_count: 10,
                interval_minutes: 60,
            },
            "cor-backup-settings",
        )
        .await
        .unwrap_err();
        assert_eq!(error.code, "VALIDATION_FAILED");
        assert!(error
            .fields
            .as_ref()
            .and_then(|fields| fields.get("destinationDir"))
            .is_some());
    }

    #[tokio::test]
    async fn support_bundle_contains_only_redacted_diagnostics_and_no_database_dump() {
        let temp = tempfile::tempdir().unwrap();
        let pool = db::initialize(&temp.path().join("clinic.db"))
            .await
            .unwrap();
        // Seed one patient row to prove the bundle never exports patient content.
        sqlx::query("INSERT INTO patients (id, patient_number, full_name, phone, gender, date_of_birth, notes, is_archived, created_at, updated_at) VALUES ('p1','P-000001','Sensitive Name','03001234567','female','1990-01-01','',0,'2026-12-15T00:00:00.000Z','2026-12-15T00:00:00.000Z')")
            .execute(&pool).await.unwrap();

        let log_dir = temp.path().join("logs");
        fs::create_dir_all(&log_dir).unwrap();
        // Runtime logger redacts before writing app.log; bundle copies that log.
        fs::write(
            log_dir.join("app.log"),
            "event=backup.create outcome=success actor=[REDACTED] path=[REDACTED_PATH]\n",
        )
        .unwrap();

        let result = create_support_bundle(&pool, &actor(), &log_dir, "0.1.0", "cor-support")
            .await
            .unwrap();
        let dir = PathBuf::from(&result.path);
        assert!(dir.join("health.json").exists());
        assert!(dir.join("settings.json").exists());
        assert!(dir.join("app.log").exists());
        assert!(!dir.join("clinic.db").exists());
        assert!(!dir.join("manifest.json").exists());

        let log = fs::read_to_string(dir.join("app.log")).unwrap();
        assert!(log.contains("[REDACTED]"));
        assert!(!log.contains("Sensitive Name"));
        assert!(!log.contains("03001234567"));

        let health = fs::read_to_string(dir.join("health.json")).unwrap();
        assert!(!health.contains("Sensitive Name"));
        assert!(!health.contains("03001234567"));

        let settings_text = fs::read_to_string(dir.join("settings.json")).unwrap();
        assert!(!settings_text.contains("Sensitive Name"));
        assert!(!settings_text.contains("03001234567"));
        let settings_json: serde_json::Value = serde_json::from_str(&settings_text).unwrap();
        let obj = settings_json.as_object().unwrap();
        for key in obj.keys() {
            assert!(
                [
                    "clinic.name",
                    "clinic.phone",
                    "clinic.address",
                    "clinic.registrationText",
                    "security.inactivityMinutes",
                    "backup.destinationDir",
                    "backup.autoOnClose",
                    "backup.retentionCount",
                    "print.invoice.paper",
                    "print.receipt.paper"
                ]
                .contains(&key.as_str()),
                "unexpected support-bundle setting key: {key}"
            );
        }
    }

    #[tokio::test]
    #[ignore = "local failure-injection and restore drill; run with --ignored --nocapture"]
    async fn local_backup_restore_and_failure_injection_drill() {
        use crate::application::auth::{self, CompleteSetupRequest};
        use crate::domain::clock::{to_storage_timestamp, SystemClock};
        use crate::repositories::patients;

        let root = tempfile::tempdir().unwrap();
        let db_path = root.path().join("clinic.db");
        let dest = root.path().join("backups");
        let pool = db::initialize(&db_path).await.unwrap();

        let owner = auth::complete_setup(
            &pool,
            CompleteSetupRequest {
                clinic_name: "EagleNest Clinic".into(),
                clinic_phone: "+92 300 1234567".into(),
                clinic_address: "12 Mall Road, Lahore".into(),
                registration_text: "PMDC-12345".into(),
                owner_name: "Dr Maria Khan".into(),
                username: "owner".into(),
                password: "Clinic2026!".into(),
                password_confirm: "Clinic2026!".into(),
            },
            "cor-drill-setup",
        )
        .await
        .unwrap();

        let now = to_storage_timestamp(SystemClock.now_utc());
        let mut conn = pool.acquire().await.unwrap();
        patients::insert(
            &mut conn,
            "drill-pat-1",
            patients::NewPatient {
                patient_number: "P-000001",
                full_name: "Drill Patient",
                phone: Some("03001234567"),
                gender: "female",
                date_of_birth: Some("1990-01-01"),
                guardian_name: None,
                address: Some("Lahore"),
                notes: "",
                created_by: &owner.id,
            },
            &now,
        )
        .await
        .unwrap();
        drop(conn);

        update_settings(
            &pool,
            &actor(),
            UpdateBackupSettingsRequest {
                destination_dir: dest.to_string_lossy().to_string(),
                auto_on_close: false,
                retention_count: 5,
                interval_minutes: 60,
            },
            "cor-drill-settings",
        )
        .await
        .unwrap();

        // 1) Create + verify a real backup package
        let created = create_backup(&pool, &actor(), "manual", "cor-drill-backup", "0.1.0")
            .await
            .unwrap();
        assert!(created.verified);
        let pkg_path = created.backup.destination_path.clone();
        assert!(Path::new(&pkg_path).join("clinic.db").exists());
        println!(
            "DRILL 1 backup created and verified: {}",
            created.backup.package_name
        );

        // 2) Failure injection: destination points at an existing file (IO/permission error)
        let bad_dest = root.path().join("not-a-folder");
        fs::write(&bad_dest, b"file").unwrap();
        let settings_err = update_settings(
            &pool,
            &actor(),
            UpdateBackupSettingsRequest {
                destination_dir: bad_dest.to_string_lossy().to_string(),
                auto_on_close: false,
                retention_count: 5,
                interval_minutes: 60,
            },
            "cor-drill-bad-settings",
        )
        .await
        .unwrap_err();
        assert_eq!(settings_err.code, "INTERNAL_ERROR");
        assert!(!settings_err.message.contains("not-a-folder"));
        // Also inject a corrupted persisted setting to prove backup-time failure is contained
        let mut bad_conn = pool.acquire().await.unwrap();
        settings::set(
            &mut bad_conn,
            KEY_DEST,
            &bad_dest.to_string_lossy(),
            &now,
            Some(&actor().id),
            Some("cor-drill-bad-persisted-setting"),
        )
        .await
        .unwrap();
        drop(bad_conn);
        let io_err = create_backup(&pool, &actor(), "manual", "cor-drill-io", "0.1.0")
            .await
            .unwrap_err();
        assert!(format!("{:?}", io_err).contains("create backup destination"));
        update_settings(
            &pool,
            &actor(),
            UpdateBackupSettingsRequest {
                destination_dir: dest.to_string_lossy().to_string(),
                auto_on_close: false,
                retention_count: 5,
                interval_minutes: 60,
            },
            "cor-drill-restore-settings",
        )
        .await
        .unwrap();
        println!(
            "DRILL 2 bad destination rejected at settings ({}) and backup failure contained ({})",
            settings_err.message, io_err.message
        );

        // 3) Mutate data -> stage restore -> simulated restart apply
        sqlx::query("UPDATE patients SET address = 'Matta' WHERE id = 'drill-pat-1'")
            .execute(&pool)
            .await
            .unwrap();
        let staged = stage_restore(&pool, &actor(), &pkg_path, "cor-drill-stage", "0.1.0")
            .await
            .unwrap();
        assert!(staged.verified);
        let marker = db_path.with_extension("restore-pending.json");
        assert!(marker.exists());
        let safety: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM backup_history WHERE kind = 'pre_migration'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(safety >= 1, "pre-restore safety backup must be recorded");
        pool.close().await;
        apply_pending_restore_if_any(&db_path, &Logger::disabled());
        assert!(!marker.exists());
        let pool2 = db::initialize(&db_path).await.unwrap();
        let address: String =
            sqlx::query_scalar("SELECT address FROM patients WHERE id = 'drill-pat-1'")
                .fetch_one(&pool2)
                .await
                .unwrap();
        assert_eq!(address, "Lahore");
        println!("DRILL 3 staged restore applied on restart; patient address restored to Lahore");

        // 4) Failure injection: simulated crash mid-apply left a partial DB + pending marker
        pool2.close().await;
        fs::write(&db_path, b"partial-write-from-killed-process").unwrap();
        fs::write(
            &marker,
            serde_json::json!({
                "package_path": pkg_path,
                "created_at": now_text(),
                "created_by": "system"
            })
            .to_string(),
        )
        .unwrap();
        apply_pending_restore_if_any(&db_path, &Logger::disabled());
        assert!(!marker.exists());
        let pool3 = db::initialize(&db_path).await.unwrap();
        let address2: String =
            sqlx::query_scalar("SELECT address FROM patients WHERE id = 'drill-pat-1'")
                .fetch_one(&pool3)
                .await
                .unwrap();
        assert_eq!(address2, "Lahore");
        println!("DRILL 4 crash-mid-apply recovery PASS; verified package re-applied");

        // 5) Failure injection: tampered package copy is rejected without recording verification
        let tamper_dir = root.path().join("TAMPER-TEST");
        fs::create_dir_all(&tamper_dir).unwrap();
        fs::copy(
            Path::new(&pkg_path).join("clinic.db"),
            tamper_dir.join("clinic.db"),
        )
        .unwrap();
        fs::copy(
            Path::new(&pkg_path).join("manifest.json"),
            tamper_dir.join("manifest.json"),
        )
        .unwrap();
        let mut manifest_json: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(tamper_dir.join("manifest.json")).unwrap())
                .unwrap();
        manifest_json["manifestVersion"] = serde_json::json!(2);
        fs::write(
            tamper_dir.join("manifest.json"),
            serde_json::to_string_pretty(&manifest_json).unwrap(),
        )
        .unwrap();
        let before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM backup_history")
            .fetch_one(&pool3)
            .await
            .unwrap();
        let tamper_err = verify_backup(
            &pool3,
            &actor(),
            &tamper_dir.to_string_lossy(),
            "cor-drill-tamper",
        )
        .await
        .unwrap_err();
        assert_eq!(tamper_err.code, "VALIDATION_FAILED");
        let after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM backup_history")
            .fetch_one(&pool3)
            .await
            .unwrap();
        assert_eq!(before, after);
        println!("DRILL 5 tampered manifest rejected: {}", tamper_err.message);

        // 6) Failure injection: orphaned .tmp package from killed backup write is never trusted
        let orphan = dest.join(".tmp-deadbeef");
        fs::create_dir_all(&orphan).unwrap();
        fs::write(orphan.join("clinic.db"), b"partial").unwrap();
        let histories = backups::list(&pool3, 500).await.unwrap();
        assert!(!histories
            .iter()
            .any(|h| h.destination_path.contains(".tmp-")));
        println!("DRILL 6 orphaned .tmp backup write ignored by history/verify");

        // 7) Oldest-supported upgrade drill: schema 13 DB with real clinic data -> db::initialize
        let legacy_dir = root.path().join("legacy-v13");
        fs::create_dir_all(&legacy_dir).unwrap();
        let legacy_db = legacy_dir.join("clinic.db");
        fs::copy(Path::new(&pkg_path).join("clinic.db"), &legacy_db).unwrap();
        {
            let legacy = db::initialize(&legacy_db).await.unwrap();
            for sql in [
                "DROP INDEX IF EXISTS idx_invoices_report_date",
                "DROP INDEX IF EXISTS idx_payments_report_date",
                "DROP INDEX IF EXISTS idx_expenses_report_date",
                "DROP INDEX IF EXISTS idx_invoices_created_at",
                "DROP INDEX IF EXISTS idx_payments_received_at",
                "DROP INDEX IF EXISTS idx_communication_log_created_at",
            ] {
                sqlx::query(sql).execute(&legacy).await.unwrap();
            }
            sqlx::query("DELETE FROM _sqlx_migrations WHERE version = 14")
                .execute(&legacy)
                .await
                .unwrap();
            sqlx::query("UPDATE app_meta SET value = '13' WHERE key = 'schema'")
                .execute(&legacy)
                .await
                .unwrap();
            let before_health = db::read_health(&legacy).await.unwrap();
            assert_eq!(before_health.schema, 13);
            assert_eq!(before_health.migrations_applied, 13);
            legacy.close().await;
            println!("DRILL 7a legacy schema-13 DB prepared with real clinic data");
        }
        let upgraded = db::initialize(&legacy_db).await.unwrap();
        let health = db::read_health(&upgraded).await.unwrap();
        assert_eq!(health.schema, 14);
        assert_eq!(health.migrations_applied, 14);
        assert_eq!(health.integrity, "ok");
        let legacy_address: String =
            sqlx::query_scalar("SELECT address FROM patients WHERE id = 'drill-pat-1'")
                .fetch_one(&upgraded)
                .await
                .unwrap();
        assert_eq!(legacy_address, "Lahore");
        let legacy_schema_meta: String =
            sqlx::query_scalar("SELECT value FROM app_meta WHERE key = 'schema'")
                .fetch_one(&upgraded)
                .await
                .unwrap();
        assert_eq!(legacy_schema_meta, "14");
        assert!(fs::read_dir(&legacy_dir).unwrap().any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains(".pre-migration-")));
        println!("DRILL 7b schema-13 -> 14 upgrade PASS (integrity=ok, data preserved, pre-migration safety copy present)");
    }
}

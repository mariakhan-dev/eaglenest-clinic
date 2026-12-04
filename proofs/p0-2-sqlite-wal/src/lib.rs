//! P0-2 proof: SQLite via SQLx with ordered migrations, WAL, FK enforcement,
//! busy timeout, integrity check, and a guard against synced/network DB paths.
//!
//! Proof-workspace code only.

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Pool, Sqlite};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const MIGRATIONS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/migrations");

/// The live DB (and its WAL/SHM files) must never sit on a network or
/// cloud-synced folder. Backups may be copied to a synced folder; the live DB
/// must not.
pub fn reject_unsafe_db_location(path: &Path) -> Result<(), String> {
    let text = path.to_string_lossy().to_lowercase();

    if text.starts_with("\\\\") || text.starts_with("//") {
        return Err("Database path must not be a UNC/network share.".to_string());
    }

    for marker in [
        "onedrive",
        "dropbox",
        "google drive",
        "googledrive",
        "sharepoint",
        "icloud drive",
    ] {
        if text.contains(marker) {
            return Err(format!(
                "Database path must not be inside a synced folder (matched '{}').",
                marker
            ));
        }
    }

    Ok(())
}

#[derive(Debug)]
pub struct Db {
    pub pool: Pool<Sqlite>,
    pub path: PathBuf,
}

/// Open the local DB with the required pragmas applied to every connection.
pub async fn open_db(path: &Path) -> Result<Db, sqlx::Error> {
    reject_unsafe_db_location(path).map_err(|msg| sqlx::Error::Configuration(msg.into()))?;

    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await?;

    Ok(Db {
        pool,
        path: path.to_path_buf(),
    })
}

/// Run ordered migrations from `dir`. SQLx records versions and checksums in
/// `_sqlx_migrations`; re-running skips applied migrations and rejects changed
/// checksums.
pub async fn run_migrations(
    pool: &Pool<Sqlite>,
    dir: &Path,
) -> Result<(), sqlx::migrate::MigrateError> {
    let migrator = sqlx::migrate::Migrator::new(dir).await?;
    migrator.run(pool).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn copy_migrations(dest_root: &Path) -> PathBuf {
        let dest = dest_root.join("migrations");
        fs::create_dir_all(&dest).unwrap();
        for entry in fs::read_dir(MIGRATIONS_DIR).unwrap() {
            let entry = entry.unwrap();
            if entry.path().extension().and_then(|e| e.to_str()) == Some("sql") {
                fs::copy(entry.path(), dest.join(entry.file_name())).unwrap();
            }
        }
        dest
    }

    async fn pragma_i64(pool: &Pool<Sqlite>, sql: &'static str) -> i64 {
        sqlx::query_scalar::<_, i64>(sql)
            .fetch_one(pool)
            .await
            .unwrap()
    }

    async fn migration_count(pool: &Pool<Sqlite>) -> i64 {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM _sqlx_migrations")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn fresh_db_migrates_wal_fk_timeout_and_integrity() {
        let temp = tempfile::tempdir().unwrap();
        let migrations = copy_migrations(temp.path());
        let db = open_db(&temp.path().join("clinic.db")).await.unwrap();

        run_migrations(&db.pool, &migrations).await.unwrap();

        let journal: String = sqlx::query_scalar("PRAGMA journal_mode")
            .fetch_one(&db.pool)
            .await
            .unwrap();
        assert_eq!(journal.to_lowercase(), "wal");

        assert_eq!(pragma_i64(&db.pool, "PRAGMA foreign_keys").await, 1);
        assert_eq!(pragma_i64(&db.pool, "PRAGMA busy_timeout").await, 5000);

        let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
            .fetch_one(&db.pool)
            .await
            .unwrap();
        assert_eq!(integrity, "ok");

        assert_eq!(migration_count(&db.pool).await, 2);
    }

    #[tokio::test]
    async fn data_persists_across_reopen_and_rerun_is_idempotent() {
        let temp = tempfile::tempdir().unwrap();
        let migrations = copy_migrations(temp.path());
        let db_path = temp.path().join("clinic.db");

        let db = open_db(&db_path).await.unwrap();
        run_migrations(&db.pool, &migrations).await.unwrap();
        sqlx::query("INSERT INTO patients (id, code, full_name) VALUES ('p1', 'PAT-0001', 'Test Patient')")
            .execute(&db.pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO visits (id, patient_id, notes) VALUES ('v1', 'p1', 'First visit')")
            .execute(&db.pool)
            .await
            .unwrap();
        db.pool.close().await;

        let reopened = open_db(&db_path).await.unwrap();
        run_migrations(&reopened.pool, &migrations).await.unwrap();

        let visits: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM visits")
            .fetch_one(&reopened.pool)
            .await
            .unwrap();
        assert_eq!(visits, 1);
        assert_eq!(migration_count(&reopened.pool).await, 2);
    }

    #[tokio::test]
    async fn foreign_key_violation_is_rejected() {
        let temp = tempfile::tempdir().unwrap();
        let migrations = copy_migrations(temp.path());
        let db = open_db(&temp.path().join("clinic.db")).await.unwrap();
        run_migrations(&db.pool, &migrations).await.unwrap();

        let result = sqlx::query(
            "INSERT INTO visits (id, patient_id, notes) VALUES ('v1', 'missing-patient', NULL)",
        )
        .execute(&db.pool)
        .await;

        assert!(result.is_err(), "FK violation should be rejected");
    }

    #[tokio::test]
    async fn changed_migration_checksum_is_rejected() {
        let temp = tempfile::tempdir().unwrap();
        let migrations = copy_migrations(temp.path());
        let db = open_db(&temp.path().join("clinic.db")).await.unwrap();
        run_migrations(&db.pool, &migrations).await.unwrap();
        db.pool.close().await;

        let file = migrations.join("0001_init.sql");
        let mut content = fs::read_to_string(&file).unwrap();
        content.push_str("\n-- tampered after apply\n");
        fs::write(&file, content).unwrap();

        let reopened = open_db(&temp.path().join("clinic.db")).await.unwrap();
        let result = run_migrations(&reopened.pool, &migrations).await;
        assert!(result.is_err(), "changed checksum should be rejected");
    }

    #[test]
    fn synced_and_network_db_paths_are_rejected() {
        assert!(reject_unsafe_db_location(Path::new(r"C:\Users\a\OneDrive\clinic.db")).is_err());
        assert!(reject_unsafe_db_location(Path::new(r"\\server\share\clinic.db")).is_err());
        assert!(reject_unsafe_db_location(Path::new(r"C:\Users\a\Dropbox\clinic.db")).is_err());
        assert!(reject_unsafe_db_location(Path::new(r"C:\ProgramData\EagleNest\clinic.db")).is_ok());
    }
}

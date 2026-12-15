//! SQLite access, pragmas, and migration runner.
//!
//! The live database (including WAL/SHM files) must stay on a local disk.
//! Cloud-synced and UNC locations are rejected; only completed backup packages
//! may be copied to a synced folder.

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Pool, Sqlite, SqlitePool};
use std::path::Path;
use std::time::Duration;

pub const BUSY_TIMEOUT_MS: u64 = 5_000;

static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("unsafe database location: {0}")]
    UnsafeLocation(String),
    #[error("database directory: {0}")]
    Io(#[from] std::io::Error),
    #[error("database: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("migration: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
}

/// Reject UNC/network shares and known cloud-sync folders for the live DB.
pub fn reject_unsafe_db_location(path: &Path) -> Result<(), DbError> {
    let text = path.to_string_lossy().to_lowercase();

    if text.starts_with("\\\\") || text.starts_with("//") {
        return Err(DbError::UnsafeLocation(
            "Database path must not be a UNC/network share.".to_string(),
        ));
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
            return Err(DbError::UnsafeLocation(format!(
                "Database path must not be inside a synced folder (matched '{marker}')."
            )));
        }
    }

    Ok(())
}

/// Open (or create) the local DB, apply pragmas to every pooled connection, and
/// run ordered migrations. Re-running is idempotent and checksum-verified.
pub async fn initialize(path: &Path) -> Result<SqlitePool, DbError> {
    reject_unsafe_db_location(path)?;

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // Best-effort local safety copy before migrations/open for existing DBs.
    // Never blocks fresh install; copy is local-only (path already validated as safe/local).
    if path.exists() {
        let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
        let base = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("clinic");
        let backup_path = path.with_file_name(format!("{base}.pre-migration-{stamp}.bak"));
        if !backup_path.exists() {
            let _ = std::fs::copy(path, &backup_path);
        }
    }

    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_millis(BUSY_TIMEOUT_MS));

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    MIGRATOR.run(&pool).await?;

    Ok(pool)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthFacts {
    pub schema: i64,
    pub migrations_applied: i64,
    pub integrity: String,
    pub journal_mode: String,
    pub foreign_keys: bool,
    pub busy_timeout_ms: i64,
}

pub async fn read_health(pool: &Pool<Sqlite>) -> Result<HealthFacts, sqlx::Error> {
    let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_one(pool)
        .await?;
    let journal_mode: String = sqlx::query_scalar("PRAGMA journal_mode")
        .fetch_one(pool)
        .await?;
    let foreign_keys: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
        .fetch_one(pool)
        .await?;
    let busy_timeout_ms: i64 = sqlx::query_scalar("PRAGMA busy_timeout")
        .fetch_one(pool)
        .await?;
    let migrations_applied: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = 1")
            .fetch_one(pool)
            .await?;
    let schema: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version), 0) FROM _sqlx_migrations WHERE success = 1",
    )
    .fetch_one(pool)
    .await?;

    Ok(HealthFacts {
        schema,
        migrations_applied,
        integrity,
        journal_mode,
        foreign_keys: foreign_keys != 0,
        busy_timeout_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn open_temp_db() -> (tempfile::TempDir, SqlitePool) {
        let temp = tempfile::tempdir().unwrap();
        let pool = initialize(&temp.path().join("data").join("clinic.db"))
            .await
            .unwrap();
        (temp, pool)
    }

    #[tokio::test]
    async fn fresh_database_migrates_with_required_pragmas() {
        let (_temp, pool) = open_temp_db().await;
        let facts = read_health(&pool).await.unwrap();

        assert_eq!(facts.schema, 14);
        assert_eq!(facts.migrations_applied, 14);
        assert_eq!(facts.integrity, "ok");
        assert_eq!(facts.journal_mode.to_lowercase(), "wal");
        assert!(facts.foreign_keys);
        assert_eq!(facts.busy_timeout_ms, BUSY_TIMEOUT_MS as i64);

        let schema_value: String =
            sqlx::query_scalar("SELECT value FROM app_meta WHERE key = 'schema'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(schema_value, "14");
    }

    #[tokio::test]
    async fn reopening_keeps_data_and_migrations_are_idempotent() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("clinic.db");

        {
            let pool = initialize(&path).await.unwrap();
            sqlx::query(
                "INSERT INTO app_meta (key, value, updated_at) VALUES ('owner', 'set', 'now')",
            )
            .execute(&pool)
            .await
            .unwrap();
            pool.close().await;
        }

        let pool = initialize(&path).await.unwrap();
        let facts = read_health(&pool).await.unwrap();
        assert_eq!(facts.migrations_applied, 14);

        let owner: String = sqlx::query_scalar("SELECT value FROM app_meta WHERE key = 'owner'")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(owner, "set");
    }

    #[test]
    fn rejects_network_and_synced_locations() {
        for bad in [
            r"\\server\share\clinic.db",
            r"//server/share/clinic.db",
            r"C:\Users\Ali\OneDrive\clinic.db",
            r"C:\Users\Ali\Dropbox\clinic\clinic.db",
            r"C:\Users\Ali\Google Drive\clinic.db",
            r"C:\Users\Ali\SharePoint\clinic.db",
            r"C:\Users\Ali\iCloud Drive\clinic.db",
        ] {
            assert!(
                reject_unsafe_db_location(Path::new(bad)).is_err(),
                "{bad} should be rejected"
            );
        }
        assert!(reject_unsafe_db_location(Path::new(
            r"C:\Users\Ali\AppData\Roaming\EagleNest\clinic.db"
        ))
        .is_ok());
    }
}

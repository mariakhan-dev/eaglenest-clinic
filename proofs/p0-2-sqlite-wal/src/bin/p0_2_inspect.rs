//! P0-2 inspection harness: prints real PRAGMA values, migration rows, and WAL
//! file behaviour for the evidence log. Proof-workspace code only.

use p0_2_sqlite_wal::{open_db, reject_unsafe_db_location, run_migrations, MIGRATIONS_DIR};
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{ConnectOptions, Connection};
use std::path::{Path, PathBuf};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let demo_dir = PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phase-0-evidence/P0-2-sqlite-wal/demo"
    ));
    std::fs::create_dir_all(&demo_dir)?;
    let db_path = demo_dir.join("clinic.db");
    let _ = std::fs::remove_file(&db_path);

    println!("db_path={}", db_path.display());
    println!("migrations_dir={MIGRATIONS_DIR}");

    let db = open_db(&db_path).await?;
    run_migrations(&db.pool, Path::new(MIGRATIONS_DIR)).await?;

    let journal: String = sqlx::query_scalar("PRAGMA journal_mode")
        .fetch_one(&db.pool)
        .await?;
    let foreign_keys: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
        .fetch_one(&db.pool)
        .await?;
    let busy_timeout: i64 = sqlx::query_scalar("PRAGMA busy_timeout")
        .fetch_one(&db.pool)
        .await?;
    let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_one(&db.pool)
        .await?;

    println!("pragma_journal_mode={journal}");
    println!("pragma_foreign_keys={foreign_keys}");
    println!("pragma_busy_timeout={busy_timeout}");
    println!("pragma_integrity_check={integrity}");

    println!("--- _sqlx_migrations rows ---");
    let rows: Vec<(i64, String, bool)> =
        sqlx::query_as("SELECT version, description, success FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&db.pool)
            .await?;
    for (version, description, success) in rows {
        println!("version={version} description={description} success={success}");
    }

    // Write through the pool so the WAL file is populated, then show WAL/SHM files.
    sqlx::query("INSERT INTO patients (id, code, full_name) VALUES ('p-inspect', 'PAT-9001', 'WAL Demo')")
        .execute(&db.pool)
        .await?;
    println!("--- files before checkpoint ---");
    for path in wal_related_files(&db_path) {
        println!(
            "{} exists={} bytes={}",
            path.file_name().unwrap().to_string_lossy(),
            path.exists(),
            std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0)
        );
    }

    let checkpoint: (i64, i64, i64) = sqlx::query_as("PRAGMA wal_checkpoint(TRUNCATE)")
        .fetch_one(&db.pool)
        .await?;
    println!(
        "wal_checkpoint(busy, log, checkpointed)={:?}",
        checkpoint
    );
    println!("--- files after checkpoint ---");
    for path in wal_related_files(&db_path) {
        println!(
            "{} exists={} bytes={}",
            path.file_name().unwrap().to_string_lossy(),
            path.exists(),
            std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0)
        );
    }

    db.pool.close().await;

    // Second connection proves the data survives a real close/reopen cycle.
    let options = SqliteConnectOptions::new()
        .filename(&db_path)
        .create_if_missing(false)
        .read_only(true);
    let mut conn = options.connect().await?;
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM patients")
        .fetch_one(&mut conn)
        .await?;
    println!("patients_after_reopen={count}");
    conn.close().await?;

    println!(
        "sync_policy_onedrive={:?}",
        reject_unsafe_db_location(Path::new(r"C:\Users\a\OneDrive\clinic.db"))
    );
    println!(
        "sync_policy_unc={:?}",
        reject_unsafe_db_location(Path::new(r"\\server\share\clinic.db"))
    );
    println!(
        "sync_policy_local={:?}",
        reject_unsafe_db_location(Path::new(r"C:\ProgramData\EagleNest\clinic.db"))
    );

    Ok(())
}

fn wal_related_files(db_path: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for suffix in ["-wal", "-shm"] {
        let mut name = db_path.as_os_str().to_os_string();
        name.push(suffix);
        out.push(PathBuf::from(name));
    }
    out
}

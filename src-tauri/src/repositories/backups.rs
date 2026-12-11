use crate::domain::backup::BackupHistoryDto;
use sqlx::{Row, SqlitePool};

pub async fn insert(
    pool: &SqlitePool,
    b: &BackupHistoryDto,
    manifest_json: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO backup_history (id, kind, status, destination_path, package_name, manifest_json, checksum_sha256, bytes_total, schema_version, app_version, created_at, created_by, verified_at, error_message)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&b.id)
    .bind(&b.kind)
    .bind(&b.status)
    .bind(&b.destination_path)
    .bind(&b.package_name)
    .bind(manifest_json)
    .bind(&b.checksum_sha256)
    .bind(b.bytes_total)
    .bind(b.schema_version)
    .bind(&b.app_version)
    .bind(&b.created_at)
    .bind(&b.created_by)
    .bind(&b.verified_at)
    .bind(&b.error_message)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list(pool: &SqlitePool, limit: i64) -> Result<Vec<BackupHistoryDto>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, kind, status, destination_path, package_name, checksum_sha256, bytes_total, schema_version, app_version, created_at, created_by, verified_at, error_message
         FROM backup_history ORDER BY created_at DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| BackupHistoryDto {
            id: r.get("id"),
            kind: r.get("kind"),
            status: r.get("status"),
            destination_path: r.get("destination_path"),
            package_name: r.get("package_name"),
            checksum_sha256: r.get("checksum_sha256"),
            bytes_total: r.get::<i64, _>("bytes_total"),
            schema_version: r.get::<i64, _>("schema_version"),
            app_version: r.get("app_version"),
            created_at: r.get("created_at"),
            created_by: r.get("created_by"),
            verified_at: r.get("verified_at"),
            error_message: r.get("error_message"),
        })
        .collect())
}

#[allow(dead_code)]
pub async fn mark_verified(
    pool: &SqlitePool,
    id: &str,
    verified_at: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE backup_history SET status='verified', verified_at=?, error_message=NULL WHERE id=?",
    )
    .bind(verified_at)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

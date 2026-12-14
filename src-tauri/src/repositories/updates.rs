//! Update history storage (metadata only).

use sqlx::SqlitePool;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateHistoryRecord {
    pub id: String,
    pub checked_at: String,
    pub channel: String,
    pub result: String,
    pub from_version: String,
    pub to_version: Option<String>,
    pub release_notes: Option<String>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub created_by: Option<String>,
    pub correlation_id: Option<String>,
}

pub async fn insert(pool: &SqlitePool, record: &UpdateHistoryRecord) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO update_history
            (id, checked_at, channel, result, from_version, to_version, release_notes,
             error_code, error_message, created_by, correlation_id)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&record.id)
    .bind(&record.checked_at)
    .bind(&record.channel)
    .bind(&record.result)
    .bind(&record.from_version)
    .bind(record.to_version.as_deref())
    .bind(record.release_notes.as_deref())
    .bind(record.error_code.as_deref())
    .bind(record.error_message.as_deref())
    .bind(record.created_by.as_deref())
    .bind(record.correlation_id.as_deref())
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list(pool: &SqlitePool, limit: i64) -> Result<Vec<UpdateHistoryRecord>, sqlx::Error> {
    let rows = sqlx::query_as::<
        _,
        (
            String,
            String,
            String,
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
        ),
    >(
        "SELECT id, checked_at, channel, result, from_version, to_version, release_notes,
                error_code, error_message, created_by, correlation_id
         FROM update_history
         ORDER BY checked_at DESC
         LIMIT ?",
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(
            |(
                id,
                checked_at,
                channel,
                result,
                from_version,
                to_version,
                release_notes,
                error_code,
                error_message,
                created_by,
                correlation_id,
            )| UpdateHistoryRecord {
                id,
                checked_at,
                channel,
                result,
                from_version,
                to_version,
                release_notes,
                error_code,
                error_message,
                created_by,
                correlation_id,
            },
        )
        .collect())
}

//! Append-only audit SQL.
//!
//! Callers must pass already-redacted summaries. Passwords, secrets, full
//! clinical notes, and message bodies must never reach this table.

use sqlx::{QueryBuilder, Row, Sqlite, SqliteConnection, SqlitePool};

#[derive(Debug, Clone, Copy)]
pub struct NewAudit<'a> {
    pub actor_user_id: Option<&'a str>,
    pub actor_name: &'a str,
    pub action: &'a str,
    pub target_type: Option<&'a str>,
    pub target_id: Option<&'a str>,
    pub outcome: &'a str,
    pub summary: &'a str,
    pub correlation_id: Option<&'a str>,
}

#[derive(Debug, Clone)]
pub struct AuditEntry {
    pub id: String,
    pub occurred_at: String,
    pub actor_user_id: Option<String>,
    pub actor_name: String,
    pub action: String,
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    pub outcome: String,
    pub summary: String,
    pub correlation_id: Option<String>,
}

pub async fn insert(
    conn: &mut SqliteConnection,
    id: &str,
    occurred_at: &str,
    entry: NewAudit<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO audit_log
            (id, occurred_at, actor_user_id, actor_name, action, target_type,
             target_id, outcome, summary, correlation_id)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(occurred_at)
    .bind(entry.actor_user_id)
    .bind(entry.actor_name)
    .bind(entry.action)
    .bind(entry.target_type)
    .bind(entry.target_id)
    .bind(entry.outcome)
    .bind(entry.summary)
    .bind(entry.correlation_id)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn list(
    pool: &SqlitePool,
    search: Option<&str>,
    outcome: Option<&str>,
    limit: i64,
) -> Result<Vec<AuditEntry>, sqlx::Error> {
    let mut builder = QueryBuilder::<Sqlite>::new(
        "SELECT id, occurred_at, actor_user_id, actor_name, action, target_type,
                target_id, outcome, summary, correlation_id
         FROM audit_log WHERE 1 = 1",
    );

    if let Some(outcome) = outcome.filter(|value| !value.is_empty()) {
        builder.push(" AND outcome = ").push_bind(outcome);
    }

    if let Some(search) = search.filter(|value| !value.trim().is_empty()) {
        let pattern = format!("%{}%", search.trim());
        builder.push(" AND (action LIKE ");
        builder.push_bind(pattern.clone());
        builder.push(" OR actor_name LIKE ");
        builder.push_bind(pattern.clone());
        builder.push(" OR summary LIKE ");
        builder.push_bind(pattern);
        builder.push(")");
    }

    builder
        .push(" ORDER BY occurred_at DESC, id DESC LIMIT ")
        .push_bind(limit.clamp(1, 500));

    let rows = builder.build().fetch_all(pool).await?;

    rows.iter()
        .map(|row| {
            Ok(AuditEntry {
                id: row.try_get("id")?,
                occurred_at: row.try_get("occurred_at")?,
                actor_user_id: row.try_get("actor_user_id")?,
                actor_name: row.try_get("actor_name")?,
                action: row.try_get("action")?,
                target_type: row.try_get("target_type")?,
                target_id: row.try_get("target_id")?,
                outcome: row.try_get("outcome")?,
                summary: row.try_get("summary")?,
                correlation_id: row.try_get("correlation_id")?,
            })
        })
        .collect()
}

pub async fn count_since(pool: &SqlitePool, since: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE occurred_at >= ?")
        .bind(since)
        .fetch_one(pool)
        .await
}

pub async fn count(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(pool)
        .await
}

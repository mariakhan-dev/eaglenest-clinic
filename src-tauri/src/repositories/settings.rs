//! Typed settings storage with change history.

use sqlx::{SqliteConnection, SqlitePool};
use std::collections::HashMap;

pub async fn get(pool: &SqlitePool, key: &str) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT value FROM settings WHERE key = ?")
        .bind(key)
        .fetch_optional(pool)
        .await
}

pub async fn get_many(
    pool: &SqlitePool,
    keys: &[&str],
) -> Result<HashMap<String, String>, sqlx::Error> {
    let mut values = HashMap::new();
    for key in keys {
        if let Some(value) = get(pool, key).await? {
            values.insert((*key).to_string(), value);
        }
    }
    Ok(values)
}

pub async fn get_i64(pool: &SqlitePool, key: &str, fallback: i64) -> Result<i64, sqlx::Error> {
    Ok(get(pool, key)
        .await?
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(fallback))
}

pub async fn current_value_conn(
    conn: &mut SqliteConnection,
    key: &str,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT value FROM settings WHERE key = ?")
        .bind(key)
        .fetch_optional(conn)
        .await
}

/// Upsert one setting and append its history row inside the caller's
/// transaction. Returns the previous value, if any.
pub async fn set(
    conn: &mut SqliteConnection,
    key: &str,
    value: &str,
    now: &str,
    actor_user_id: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<Option<String>, sqlx::Error> {
    let previous: Option<String> = sqlx::query_scalar("SELECT value FROM settings WHERE key = ?")
        .bind(key)
        .fetch_optional(&mut *conn)
        .await?;

    sqlx::query(
        "INSERT INTO settings (key, value, updated_at, updated_by)
         VALUES (?, ?, ?, ?)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value,
             updated_at = excluded.updated_at, updated_by = excluded.updated_by",
    )
    .bind(key)
    .bind(value)
    .bind(now)
    .bind(actor_user_id)
    .execute(&mut *conn)
    .await?;

    let history_id = crate::domain::ids::new_id();
    sqlx::query(
        "INSERT INTO settings_history
            (id, key, old_value, new_value, changed_at, changed_by, correlation_id)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(history_id)
    .bind(key)
    .bind(previous.as_deref())
    .bind(value)
    .bind(now)
    .bind(actor_user_id)
    .bind(correlation_id)
    .execute(&mut *conn)
    .await?;

    Ok(previous)
}

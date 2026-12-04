//! Audit log queries exposed to the UI.

use crate::application::error::AppError;
use crate::repositories::audit;
use serde::Serialize;
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AuditDto {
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

pub async fn list(
    pool: &SqlitePool,
    search: Option<String>,
    outcome: Option<String>,
    limit: Option<i64>,
) -> Result<Vec<AuditDto>, AppError> {
    if let Some(value) = outcome.as_deref() {
        if !value.is_empty() && !matches!(value, "success" | "failure" | "denied") {
            return Err(AppError::validation("Unknown audit outcome filter."));
        }
    }
    if let Some(value) = search.as_deref() {
        if value.chars().count() > 120 {
            return Err(AppError::validation("Audit search is too long."));
        }
    }

    let rows = audit::list(
        pool,
        search.as_deref(),
        outcome.as_deref(),
        limit.unwrap_or(100),
    )
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| AuditDto {
            id: row.id,
            occurred_at: row.occurred_at,
            actor_user_id: row.actor_user_id,
            actor_name: row.actor_name,
            action: row.action,
            target_type: row.target_type,
            target_id: row.target_id,
            outcome: row.outcome,
            summary: row.summary,
            correlation_id: row.correlation_id,
        })
        .collect())
}

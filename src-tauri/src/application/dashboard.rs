//! Dashboard summary assembled from real local rows.

use crate::application::audit::AuditDto;
use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::infrastructure::db;
use crate::repositories::{app_meta, audit, investigations, settings, users};
use chrono::Duration;
use serde::Serialize;
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    pub schema_version: u32,
    pub clinic_name: String,
    pub app_version: String,
    pub db_schema: i64,
    pub user_count: i64,
    pub active_user_count: i64,
    pub owner_count: i64,
    pub audit_total: i64,
    pub audit_last_24h: i64,
    pub unreviewed_investigations: i64,
    pub setup_completed_at: Option<String>,
    pub user: SessionUser,
    pub recent_audit: Vec<AuditDto>,
}

pub async fn summary(
    pool: &SqlitePool,
    user: &SessionUser,
    app_version: &str,
) -> Result<DashboardSummary, AppError> {
    let clinic_name = settings::get(pool, "clinic.name")
        .await?
        .unwrap_or_default();
    let health = db::read_health(pool).await?;
    let since = to_storage_timestamp(SystemClock.now_utc() - Duration::hours(24));
    let recent = audit::list(pool, None, None, 5).await?;

    Ok(DashboardSummary {
        schema_version: 1,
        clinic_name,
        app_version: app_version.to_string(),
        db_schema: health.schema,
        user_count: users::count(pool).await?,
        active_user_count: users::count_active(pool).await?,
        owner_count: users::count_active_owners(pool).await?,
        audit_total: audit::count(pool).await?,
        audit_last_24h: audit::count_since(pool, &since).await?,
        unreviewed_investigations: investigations::count_unreviewed(pool).await?,
        setup_completed_at: app_meta::get(pool, app_meta::SETUP_COMPLETED_KEY).await?,
        user: user.clone(),
        recent_audit: recent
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
            .collect(),
    })
}

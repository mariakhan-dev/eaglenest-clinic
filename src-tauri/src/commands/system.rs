use crate::application::health::{self, HealthSnapshot};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::infrastructure::db;
use crate::AppState;
use serde::Serialize;
use tauri::State;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub schema_version: u32,
    pub correlation_id: String,
    pub session_id: String,
    pub name: String,
    pub version: String,
    pub identifier: String,
    pub started_at: String,
    pub target_os: String,
}

#[tauri::command]
pub async fn app_health(state: State<'_, AppState>) -> Result<HealthSnapshot, CommandError> {
    let correlation_id = new_correlation_id();

    let Some(pool) = state.pool() else {
        state.logger().warn(
            "health_unavailable",
            Some(&correlation_id),
            state.db_problem_detail(),
        );
        return Err(CommandError::new(
            "DATABASE_UNAVAILABLE",
            "The local database is not ready. Please restart the app; if this persists, contact support.",
            true,
            correlation_id,
        ));
    };

    match db::read_health(pool).await {
        Ok(facts) => Ok(health::snapshot(
            facts,
            state.app_version(),
            state.started_at(),
            state.session_id(),
            correlation_id,
        )),
        Err(error) => {
            state.logger().error(
                "health_read_failed",
                Some(&correlation_id),
                &error.to_string(),
            );
            Err(CommandError::new(
                "DATABASE_UNAVAILABLE",
                "The local database could not be read. Please retry.",
                true,
                correlation_id,
            ))
        }
    }
}

#[tauri::command]
pub fn app_info(state: State<'_, AppState>) -> AppInfo {
    AppInfo {
        schema_version: 1,
        correlation_id: new_correlation_id(),
        session_id: state.session_id().to_string(),
        name: "EagleNest Clinic".to_string(),
        version: state.app_version().to_string(),
        identifier: state.identifier().to_string(),
        started_at: state.started_at().to_string(),
        target_os: std::env::consts::OS.to_string(),
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticsInfo {
    pub schema_version: u32,
    pub correlation_id: String,
    pub log_dir: String,
    pub db_path: String,
    pub restore_pending: bool,
}

#[tauri::command]
pub async fn diagnostics_info(state: State<'_, AppState>) -> Result<DiagnosticsInfo, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("settings.manage"), &correlation_id).map_err(|e| e)?;
    let pool = guard::pool(&state, &correlation_id)?;
    // db path
    let row = sqlx::query("PRAGMA database_list")
        .fetch_one(pool)
        .await
        .map_err(|_e| {
            CommandError::new(
                "DATABASE_UNAVAILABLE",
                "Could not read diagnostics info.",
                true,
                correlation_id.clone(),
            )
        })?;
    use sqlx::Row;
    let db_path: String = row.try_get::<String, _>(2).unwrap_or_default();
    let restore_pending = std::path::PathBuf::from(&db_path)
        .with_extension("restore-pending.json")
        .exists();
    Ok(DiagnosticsInfo {
        schema_version: 1,
        correlation_id,
        log_dir: state.log_dir().to_string_lossy().to_string(),
        db_path,
        restore_pending,
    })
}

#[tauri::command]
pub fn exit_app(app: tauri::AppHandle) {
    app.exit(0);
}

//! Dashboard command backed by real local rows.

use crate::application::dashboard::{self, DashboardSummary};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn dashboard_summary(
    state: State<'_, AppState>,
) -> Result<DashboardSummary, CommandError> {
    let correlation_id = new_correlation_id();
    let user = guard::require(&state, Some("dashboard.view"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    dashboard::summary(pool, &user, state.app_version())
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

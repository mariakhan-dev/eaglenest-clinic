//! Audit log command.

use crate::application::audit::{self, AuditDto};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_audit(
    state: State<'_, AppState>,
    search: Option<String>,
    outcome: Option<String>,
    limit: Option<i64>,
) -> Result<Vec<AuditDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("audit.view"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    audit::list(pool, search, outcome, limit)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

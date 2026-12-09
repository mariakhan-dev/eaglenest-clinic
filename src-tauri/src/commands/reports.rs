use crate::application::reports::{self, ExportResult};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::domain::reports::{ReportRow, ReportsSummaryDto};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_reports_summary(
    state: State<'_, AppState>,
    from: String,
    to: String,
) -> Result<ReportsSummaryDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require_any(
        &state,
        &["reports.view", "reports.finance"],
        &correlation_id,
    )?;
    let pool = guard::pool(&state, &correlation_id)?;
    reports::summary(pool, &actor, from, to)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn list_report_rows(
    state: State<'_, AppState>,
    kind: String,
    from: String,
    to: String,
) -> Result<Vec<ReportRow>, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require_any(
        &state,
        &["reports.view", "reports.finance"],
        &correlation_id,
    )?;
    let pool = guard::pool(&state, &correlation_id)?;
    reports::rows(pool, &actor, kind, from, to)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn export_report_csv(
    state: State<'_, AppState>,
    kind: String,
    from: String,
    to: String,
) -> Result<ExportResult, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("reports.export"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    reports::export_csv(pool, &actor, kind, from, to, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

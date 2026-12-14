use crate::application::updates::{self, UpdateHistoryDto, UpdateSettingsDto, UpdateStatusDto};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use serde::Serialize;
use tauri::{AppHandle, State};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInstallResult {
    pub message: String,
}

#[tauri::command]
pub async fn get_update_settings(
    state: State<'_, AppState>,
) -> Result<UpdateSettingsDto, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    updates::get_settings(pool)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn update_update_settings(
    state: State<'_, AppState>,
    request: UpdateSettingsDto,
) -> Result<UpdateSettingsDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    updates::update_settings(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn get_update_status(
    state: State<'_, AppState>,
) -> Result<UpdateStatusDto, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    updates::status(
        pool,
        state.app_version(),
        state.pending_update_mutex(),
        state.activity(),
    )
    .await
    .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn check_for_updates(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<UpdateStatusDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    updates::check_for_updates(
        &app,
        pool,
        state.pending_update_mutex(),
        state.activity(),
        Some(&actor),
        state.app_version(),
        &correlation_id,
    )
    .await
    .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn download_update(state: State<'_, AppState>) -> Result<UpdateStatusDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    updates::download_update(
        pool,
        state.pending_update_mutex(),
        state.activity(),
        Some(&actor),
        state.app_version(),
        |_, _| {},
        &correlation_id,
    )
    .await
    .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn install_update(
    state: State<'_, AppState>,
    restart_after_install: Option<bool>,
) -> Result<UpdateInstallResult, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("updates.install"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    let message = updates::install_update(
        pool,
        state.pending_update_mutex(),
        state.activity(),
        &actor,
        state.app_version(),
        restart_after_install.unwrap_or(true),
        &correlation_id,
    )
    .await
    .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    state.logger().info(
        "update_install_started",
        Some(&correlation_id),
        "signed update verified and handed to the platform installer",
    );
    Ok(UpdateInstallResult { message })
}

#[tauri::command]
pub async fn list_update_history(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> Result<Vec<UpdateHistoryDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    updates::history(pool, limit.unwrap_or(25))
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

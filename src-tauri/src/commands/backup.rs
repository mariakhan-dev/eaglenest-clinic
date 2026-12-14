use crate::application::backup;
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::backup::{
    BackupHistoryDto, BackupOperationResult, BackupSettingsDto, CreateBackupRequest,
    RestoreBackupRequest, SupportBundleResult, UpdateBackupSettingsRequest, VerifyBackupRequest,
};
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_backup_settings(
    state: State<'_, AppState>,
) -> Result<BackupSettingsDto, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    backup::get_settings(pool)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn update_backup_settings(
    state: State<'_, AppState>,
    request: UpdateBackupSettingsRequest,
) -> Result<BackupSettingsDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    backup::update_settings(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn list_backups(
    state: State<'_, AppState>,
) -> Result<Vec<BackupHistoryDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    backup::list_backups(pool)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn create_backup(
    state: State<'_, AppState>,
    request: Option<CreateBackupRequest>,
) -> Result<BackupOperationResult, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    let kind = request
        .and_then(|r| r.kind)
        .unwrap_or_else(|| "manual".into());
    let _activity = state.activity().begin("backup");
    backup::create_backup(pool, &actor, &kind, &correlation_id, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn verify_backup(
    state: State<'_, AppState>,
    request: VerifyBackupRequest,
) -> Result<BackupOperationResult, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    let _activity = state.activity().begin("backup_verify");
    backup::verify_backup(pool, &actor, &request.package_path, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn restore_backup(
    state: State<'_, AppState>,
    request: RestoreBackupRequest,
) -> Result<BackupOperationResult, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    let _activity = state.activity().begin("backup_restore");
    backup::stage_restore(
        pool,
        &actor,
        &request.package_path,
        &correlation_id,
        state.app_version(),
    )
    .await
    .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn create_support_bundle(
    state: State<'_, AppState>,
) -> Result<SupportBundleResult, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    backup::create_support_bundle(
        pool,
        &actor,
        state.log_dir(),
        state.app_version(),
        &correlation_id,
    )
    .await
    .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

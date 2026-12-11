use crate::application::license;
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::domain::license::{ImportLicenseRequest, LicenseStatusDto};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_license_status(
    state: State<'_, AppState>,
) -> Result<LicenseStatusDto, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, None, &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    license::get_status(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn import_license(
    state: State<'_, AppState>,
    request: ImportLicenseRequest,
) -> Result<LicenseStatusDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    license::import_license(pool, &actor, &request.license_text, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

//! Clinic profile and security settings commands.

use crate::application::settings::{
    self, ClinicProfile, SecuritySettings, UpdateClinicProfileRequest,
};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_clinic_profile(state: State<'_, AppState>) -> Result<ClinicProfile, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, None, &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    settings::clinic_profile(pool)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn update_clinic_profile(
    state: State<'_, AppState>,
    request: UpdateClinicProfileRequest,
) -> Result<ClinicProfile, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    settings::update_clinic_profile(pool, &actor, request, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn get_security_settings(
    state: State<'_, AppState>,
) -> Result<SecuritySettings, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    settings::security_settings(pool)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn update_security_settings(
    state: State<'_, AppState>,
    inactivity_minutes: i64,
) -> Result<SecuritySettings, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    let updated =
        settings::update_security_settings(pool, &actor, inactivity_minutes, &correlation_id)
            .await
            .map_err(|error| {
                CommandError::from_app(error, correlation_id.clone(), state.logger())
            })?;

    if let Some(session) = state.session().as_mut() {
        session.inactivity_minutes = updated.inactivity_minutes.clamp(1, 120);
    }
    Ok(updated)
}

#[tauri::command]
pub async fn get_prescription_settings(
    state: State<'_, AppState>,
) -> Result<crate::application::settings::PrescriptionSettings, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::settings::prescription_settings(pool)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn update_prescription_settings(
    state: State<'_, AppState>,
    request: crate::application::settings::UpdatePrescriptionSettingsRequest,
) -> Result<crate::application::settings::PrescriptionSettings, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::settings::update_prescription_settings(
        pool,
        &actor,
        request,
        &correlation_id,
    )
    .await
    .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn get_print_settings(
    state: State<'_, AppState>,
) -> Result<crate::application::settings::PrintSettings, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require_any(
        &state,
        &[
            "settings.manage",
            "reports.view",
            "reports.finance",
            "billing.manage",
        ],
        &correlation_id,
    )?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::settings::print_settings(pool)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn update_print_settings(
    state: State<'_, AppState>,
    request: crate::application::settings::UpdatePrintSettingsRequest,
) -> Result<crate::application::settings::PrintSettings, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::settings::update_print_settings(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

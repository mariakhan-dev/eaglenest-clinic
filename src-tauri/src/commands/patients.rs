//! Patient registry commands.

use crate::application::patients::{
    self, AddAlertRequest, CreatePatientRequest, PatientAlertDto, PatientDetailDto, PatientDto,
};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_patients(
    state: State<'_, AppState>,
    search: Option<String>,
    include_archived: Option<bool>,
) -> Result<Vec<PatientDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("patients.view"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    patients::list_patients(
        pool,
        search.as_deref(),
        include_archived.unwrap_or(false),
        200,
    )
    .await
    .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn get_patient(
    state: State<'_, AppState>,
    patient_id: String,
) -> Result<PatientDetailDto, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("patients.view"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    patients::get_patient(pool, &patient_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn create_patient(
    state: State<'_, AppState>,
    request: CreatePatientRequest,
) -> Result<PatientDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("patients.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    patients::create_patient(pool, &actor, request, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn add_patient_alert(
    state: State<'_, AppState>,
    patient_id: String,
    request: AddAlertRequest,
) -> Result<PatientAlertDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("patients.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    patients::add_patient_alert(pool, &actor, &patient_id, request, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn update_patient(
    state: State<'_, AppState>,
    patient_id: String,
    request: CreatePatientRequest,
) -> Result<PatientDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("patients.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    patients::update_patient(pool, &actor, &patient_id, request, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn set_patient_archived(
    state: State<'_, AppState>,
    patient_id: String,
    archived: bool,
) -> Result<PatientDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("patients.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    patients::set_patient_archived(pool, &actor, &patient_id, archived, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

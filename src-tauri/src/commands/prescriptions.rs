use crate::application::prescriptions::{
    self, AmendPrescriptionRequest, FinalizePrescriptionRequest, MedicineDto, MedicineInput,
    PrescriptionDto, PrescriptionPrintDto, PrescriptionSnapshotDto, SavePrescriptionDraftRequest,
};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_medicines(
    state: State<'_, AppState>,
    search: Option<String>,
    include_inactive: Option<bool>,
) -> Result<Vec<MedicineDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("prescriptions.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    prescriptions::list_medicines(pool, search, include_inactive.unwrap_or(false))
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn upsert_medicine(
    state: State<'_, AppState>,
    input: MedicineInput,
) -> Result<MedicineDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?; // catalog admin in Settings
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    prescriptions::upsert_medicine(pool, &actor, input, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn list_prescriptions(
    state: State<'_, AppState>,
    patient_id: Option<String>,
    encounter_id: Option<String>,
) -> Result<Vec<PrescriptionDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("prescriptions.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    prescriptions::list_prescriptions(pool, patient_id, encounter_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn get_prescription(
    state: State<'_, AppState>,
    prescription_id: String,
) -> Result<PrescriptionDto, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("prescriptions.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    prescriptions::get_prescription(pool, &prescription_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn save_prescription_draft(
    state: State<'_, AppState>,
    request: SavePrescriptionDraftRequest,
) -> Result<PrescriptionDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("prescriptions.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    prescriptions::save_prescription_draft(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn finalize_prescription(
    state: State<'_, AppState>,
    request: FinalizePrescriptionRequest,
) -> Result<PrescriptionDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("prescriptions.finalize"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    prescriptions::finalize_prescription(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn amend_prescription(
    state: State<'_, AppState>,
    request: AmendPrescriptionRequest,
) -> Result<PrescriptionDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("prescriptions.finalize"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    prescriptions::amend_prescription(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn list_prescription_snapshots(
    state: State<'_, AppState>,
    prescription_id: String,
) -> Result<Vec<PrescriptionSnapshotDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("prescriptions.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    prescriptions::list_prescription_snapshots(pool, &prescription_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn get_prescription_print(
    state: State<'_, AppState>,
    prescription_id: String,
) -> Result<PrescriptionPrintDto, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("prescriptions.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    prescriptions::get_prescription_print(pool, &prescription_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

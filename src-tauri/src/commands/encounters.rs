use crate::application::encounters::{
    self, AmendEncounterRequest, EncounterDto, EncounterSnapshotDto, FinalizeEncounterRequest,
    SaveEncounterDraftRequest,
};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_encounters(
    state: State<'_, AppState>,
    patient_id: Option<String>,
) -> Result<Vec<EncounterDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("encounters.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    encounters::list_encounters(pool, patient_id.as_deref())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn get_encounter(
    state: State<'_, AppState>,
    encounter_id: String,
) -> Result<EncounterDto, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("encounters.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    encounters::get_encounter(pool, &encounter_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn list_encounter_snapshots(
    state: State<'_, AppState>,
    encounter_id: String,
) -> Result<Vec<EncounterSnapshotDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("encounters.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    encounters::list_encounter_snapshots(pool, &encounter_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn save_encounter_draft(
    state: State<'_, AppState>,
    request: SaveEncounterDraftRequest,
) -> Result<EncounterDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("encounters.create"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    let _activity = state.activity().begin("encounter_draft");
    encounters::save_encounter_draft(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn finalize_encounter(
    state: State<'_, AppState>,
    request: FinalizeEncounterRequest,
) -> Result<EncounterDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("encounters.finalize"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    let _activity = state.activity().begin("encounter_finalize");
    encounters::finalize_encounter(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn amend_encounter(
    state: State<'_, AppState>,
    request: AmendEncounterRequest,
) -> Result<EncounterDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("encounters.finalize"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    let _activity = state.activity().begin("encounter_amend");
    encounters::amend_encounter(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

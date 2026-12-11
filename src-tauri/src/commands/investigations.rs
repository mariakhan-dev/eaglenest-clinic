use crate::application::investigations::{self, *};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_investigation_catalog(
    state: State<'_, AppState>,
    include_inactive: Option<bool>,
) -> Result<Vec<CatalogItemDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("investigations.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    investigations::list_catalog(pool, include_inactive.unwrap_or(false))
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn upsert_investigation_catalog(
    state: State<'_, AppState>,
    input: CatalogItemInput,
) -> Result<CatalogItemDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    investigations::upsert_catalog(pool, &actor, input, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn list_investigation_orders(
    state: State<'_, AppState>,
    patient_id: Option<String>,
) -> Result<Vec<InvestigationOrderDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("investigations.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    investigations::list_orders(pool, patient_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn create_investigation_order(
    state: State<'_, AppState>,
    request: CreateOrderRequest,
) -> Result<InvestigationOrderDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("investigations.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    investigations::create_order(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn add_investigation_result(
    state: State<'_, AppState>,
    request: AddResultRequest,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("investigations.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    investigations::add_result(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn review_investigation_order(
    state: State<'_, AppState>,
    request: ReviewOrderRequest,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("investigations.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    investigations::review_order(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn list_document_templates(
    state: State<'_, AppState>,
) -> Result<Vec<DocumentTemplateDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("documents.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    investigations::list_templates(pool)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn upsert_document_template(
    state: State<'_, AppState>,
    input: DocumentTemplateInput,
) -> Result<DocumentTemplateDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    investigations::upsert_template(pool, &actor, input, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn list_clinical_documents(
    state: State<'_, AppState>,
    patient_id: Option<String>,
) -> Result<Vec<ClinicalDocumentDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("documents.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    investigations::list_documents(pool, patient_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn create_clinical_document(
    state: State<'_, AppState>,
    request: CreateDocumentRequest,
) -> Result<ClinicalDocumentDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("documents.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    investigations::create_document(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn finalize_clinical_document(
    state: State<'_, AppState>,
    request: FinalizeDocumentRequest,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("documents.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    investigations::finalize_document(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn amend_clinical_document(
    state: State<'_, AppState>,
    request: AmendDocumentRequest,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("documents.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    investigations::amend_document(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn list_referrals(
    state: State<'_, AppState>,
    patient_id: Option<String>,
) -> Result<Vec<ReferralDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("documents.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    investigations::list_referrals(pool, patient_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn create_referral(
    state: State<'_, AppState>,
    request: CreateReferralRequest,
) -> Result<ReferralDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("documents.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    investigations::create_referral(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn update_referral_status(
    state: State<'_, AppState>,
    request: UpdateReferralStatusRequest,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("documents.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    investigations::update_referral_status(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

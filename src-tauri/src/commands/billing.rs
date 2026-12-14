use crate::application::billing::{self, *};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_services(
    state: State<'_, AppState>,
    include_inactive: Option<bool>,
) -> Result<Vec<ServiceDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("billing.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    billing::list_services(pool, include_inactive.unwrap_or(false))
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn upsert_service(
    state: State<'_, AppState>,
    input: ServiceInput,
) -> Result<ServiceDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    billing::upsert_service(pool, &actor, input, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn list_invoices(
    state: State<'_, AppState>,
    patient_id: Option<String>,
) -> Result<Vec<InvoiceDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("billing.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    billing::list_invoices(pool, patient_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn save_invoice_draft(
    state: State<'_, AppState>,
    request: SaveInvoiceDraftRequest,
) -> Result<InvoiceDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("billing.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    let _activity = state.activity().begin("invoice_draft");
    billing::save_invoice_draft(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn post_invoice(
    state: State<'_, AppState>,
    request: PostInvoiceRequest,
) -> Result<InvoiceDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("billing.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    let _activity = state.activity().begin("invoice_post");
    billing::post_invoice(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn void_invoice_draft(
    state: State<'_, AppState>,
    request: VoidInvoiceDraftRequest,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("billing.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    billing::void_invoice_draft(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn list_payments(
    state: State<'_, AppState>,
    patient_id: Option<String>,
) -> Result<Vec<PaymentDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("payments.receive"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    billing::list_payments(pool, patient_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn receive_payment(
    state: State<'_, AppState>,
    request: ReceivePaymentRequest,
) -> Result<PaymentDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("payments.receive"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    let _activity = state.activity().begin("payment_receive");
    billing::receive_payment(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn get_patient_balance(
    state: State<'_, AppState>,
    patient_id: String,
) -> Result<i64, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("billing.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    billing::get_patient_balance(pool, patient_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

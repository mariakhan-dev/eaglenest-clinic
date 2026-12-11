use crate::application::whatsapp;
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::domain::whatsapp as dto;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_whatsapp_templates(
    state: State<'_, AppState>,
) -> Result<Vec<dto::WhatsappTemplateDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("reminders.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    whatsapp::list_templates(pool)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn upsert_whatsapp_template(
    state: State<'_, AppState>,
    request: dto::UpsertTemplateRequest,
) -> Result<dto::WhatsappTemplateDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("templates.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    whatsapp::upsert_template(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn list_reminders_v2(
    state: State<'_, AppState>,
    status: Option<String>,
) -> Result<Vec<serde_json::Value>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("reminders.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    whatsapp::list_reminders(pool, status.as_deref())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn prepare_reminder_message(
    state: State<'_, AppState>,
    request: dto::PrepareReminderRequest,
) -> Result<dto::PreparedMessageDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("reminders.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    whatsapp::prepare_reminder_message(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn mark_communication(
    state: State<'_, AppState>,
    request: dto::MarkCommunicationRequest,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("reminders.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    whatsapp::mark_communication(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn list_communication_log(
    state: State<'_, AppState>,
) -> Result<Vec<dto::CommunicationLogDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("reminders.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    whatsapp::list_communication_log(pool)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

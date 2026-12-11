//! Follow-up, schedule, and reminder commands.

use crate::application::followups::{
    self, AddClosureRequest, AddLeaveRequest, ClosureDto, CreateFollowUpRequest, FollowUpDto,
    LeaveDto, ReminderDto,
};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_follow_ups(
    state: State<'_, AppState>,
    status: Option<String>,
) -> Result<Vec<FollowUpDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("appointments.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    followups::list_follow_ups(pool, status.as_deref())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn create_follow_up(
    state: State<'_, AppState>,
    request: CreateFollowUpRequest,
) -> Result<FollowUpDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("appointments.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    followups::create_follow_up(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn set_follow_up_status(
    state: State<'_, AppState>,
    follow_up_id: String,
    status: String,
) -> Result<FollowUpDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("appointments.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    followups::set_follow_up_status(pool, &actor, &follow_up_id, &status, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn list_closures(
    state: State<'_, AppState>,
    from: String,
    to: String,
) -> Result<Vec<ClosureDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("appointments.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    followups::list_closures(pool, &from, &to)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn add_closure(
    state: State<'_, AppState>,
    request: AddClosureRequest,
) -> Result<ClosureDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    followups::add_closure(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn list_leave(
    state: State<'_, AppState>,
    from: String,
    to: String,
) -> Result<Vec<LeaveDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("appointments.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    followups::list_leaves(pool, &from, &to)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn add_leave(
    state: State<'_, AppState>,
    request: AddLeaveRequest,
) -> Result<LeaveDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    followups::add_leave(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn list_reminders(
    state: State<'_, AppState>,
    status: Option<String>,
) -> Result<Vec<ReminderDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("appointments.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    followups::list_reminders(pool, status.as_deref())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn delete_closure(
    state: State<'_, AppState>,
    closure_id: String,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    followups::delete_closure(pool, &actor, &closure_id, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn delete_leave(
    state: State<'_, AppState>,
    leave_id: String,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("settings.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    followups::delete_leave(pool, &actor, &leave_id, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn set_reminder_status(
    state: State<'_, AppState>,
    reminder_id: String,
    status: String,
) -> Result<ReminderDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("appointments.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    followups::set_reminder_status(pool, &actor, &reminder_id, &status, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

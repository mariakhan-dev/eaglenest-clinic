//! Appointment and queue commands.

use crate::application::appointments::{
    self, AppointmentDto, CreateAppointmentRequest, QueueDto, RescheduleRequest, StaffDto,
    WalkInRequest,
};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_appointment_staff(
    state: State<'_, AppState>,
) -> Result<Vec<StaffDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require_any(
        &state,
        &["appointments.manage", "queue.manage"],
        &correlation_id,
    )?;
    let pool = guard::pool(&state, &correlation_id)?;
    appointments::list_staff(pool)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn list_appointments(
    state: State<'_, AppState>,
    date: Option<String>,
) -> Result<Vec<AppointmentDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("appointments.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    appointments::list_appointments(pool, date.as_deref())
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn list_appointments_range(
    state: State<'_, AppState>,
    from: String,
    to: String,
) -> Result<Vec<AppointmentDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("appointments.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    appointments::list_appointments_range(pool, &from, &to)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn get_queue(
    state: State<'_, AppState>,
    date: Option<String>,
) -> Result<QueueDto, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require_any(
        &state,
        &["queue.manage", "appointments.manage"],
        &correlation_id,
    )?;
    let pool = guard::pool(&state, &correlation_id)?;
    appointments::get_queue(pool, date.as_deref())
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn create_appointment(
    state: State<'_, AppState>,
    request: CreateAppointmentRequest,
) -> Result<AppointmentDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("appointments.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    appointments::create_appointment(pool, &actor, request, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn create_walk_in(
    state: State<'_, AppState>,
    request: WalkInRequest,
) -> Result<AppointmentDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("queue.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    appointments::create_walk_in(pool, &actor, request, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn check_in_appointment(
    state: State<'_, AppState>,
    appointment_id: String,
) -> Result<AppointmentDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require_any(
        &state,
        &["appointments.manage", "queue.manage"],
        &correlation_id,
    )?;
    let pool = guard::pool(&state, &correlation_id)?;
    appointments::check_in_appointment(pool, &actor, &appointment_id, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn set_appointment_status(
    state: State<'_, AppState>,
    appointment_id: String,
    status: String,
    reason: Option<String>,
) -> Result<AppointmentDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require_any(
        &state,
        &["appointments.manage", "queue.manage"],
        &correlation_id,
    )?;
    let pool = guard::pool(&state, &correlation_id)?;
    appointments::set_appointment_status(
        pool,
        &actor,
        &appointment_id,
        &status,
        reason.as_deref().unwrap_or(""),
        &correlation_id,
    )
    .await
    .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn reschedule_appointment(
    state: State<'_, AppState>,
    appointment_id: String,
    request: RescheduleRequest,
) -> Result<AppointmentDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("appointments.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    appointments::reschedule_appointment(pool, &actor, &appointment_id, request, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

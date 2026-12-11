//! User administration commands.

use crate::application::users::{self, CreateUserRequest, RoleDto, UserDto};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_users(state: State<'_, AppState>) -> Result<Vec<UserDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("users.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    users::list_users(pool)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn list_roles(state: State<'_, AppState>) -> Result<Vec<RoleDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("users.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    users::list_roles(pool)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn create_user(
    state: State<'_, AppState>,
    request: CreateUserRequest,
) -> Result<UserDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("users.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    users::create_user(pool, &actor, request, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn set_user_active(
    state: State<'_, AppState>,
    user_id: String,
    active: bool,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("users.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    users::set_user_active(pool, &actor, &user_id, active, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn reset_user_password(
    state: State<'_, AppState>,
    user_id: String,
    new_password: String,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("users.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    users::reset_user_password(pool, &actor, &user_id, &new_password, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

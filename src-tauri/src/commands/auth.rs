//! Authentication and session commands.

use crate::application::auth::{
    self, CompleteSetupRequest, SessionResult, SessionState, SessionStatus, SetupStatus,
    DEFAULT_INACTIVITY_MINUTES,
};
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::clock::{Clock, SystemClock};
use crate::domain::ids::new_correlation_id;
use crate::repositories::settings;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn setup_status(state: State<'_, AppState>) -> Result<SetupStatus, CommandError> {
    let correlation_id = new_correlation_id();
    let pool = guard::pool(&state, &correlation_id)?;
    auth::setup_status(pool)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

#[tauri::command]
pub async fn complete_setup(
    state: State<'_, AppState>,
    request: CompleteSetupRequest,
) -> Result<SessionResult, CommandError> {
    let correlation_id = new_correlation_id();
    let pool = guard::pool(&state, &correlation_id)?;
    let session = auth::complete_setup(pool, request, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id.clone(), state.logger()))?;
    let inactivity = settings::get_i64(
        pool,
        "security.inactivityMinutes",
        DEFAULT_INACTIVITY_MINUTES,
    )
    .await
    .unwrap_or(DEFAULT_INACTIVITY_MINUTES);

    *state.session() = Some(SessionState::new(
        session.clone(),
        inactivity,
        SystemClock.now_utc(),
    ));

    Ok(SessionResult {
        schema_version: 1,
        session,
        inactivity_minutes: inactivity,
    })
}

#[tauri::command]
pub async fn login(
    state: State<'_, AppState>,
    username: String,
    password: String,
) -> Result<SessionResult, CommandError> {
    let correlation_id = new_correlation_id();
    let pool = guard::pool(&state, &correlation_id)?;
    let (session, inactivity) = auth::authenticate(pool, &username, &password, &correlation_id)
        .await
        .map_err(|error| CommandError::from_app(error, correlation_id.clone(), state.logger()))?;

    *state.session() = Some(SessionState::new(
        session.clone(),
        inactivity,
        SystemClock.now_utc(),
    ));

    Ok(SessionResult {
        schema_version: 1,
        session,
        inactivity_minutes: inactivity,
    })
}

#[tauri::command]
pub async fn logout(state: State<'_, AppState>) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let session = state.session().take();
    let Some(session) = session else {
        return Ok(());
    };

    if let Ok(pool) = guard::pool(&state, &correlation_id) {
        if let Err(error) = auth::record_logout(pool, &session.user, &correlation_id).await {
            state.logger().error(
                "logout_audit_failed",
                Some(&correlation_id),
                error.detail.as_deref().unwrap_or("audit write failed"),
            );
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn lock_session(
    state: State<'_, AppState>,
    reason: Option<String>,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let (user, already_locked) = {
        let mut guard = state.session();
        let Some(session) = guard.as_mut() else {
            return Err(CommandError::new(
                "AUTH_REQUIRED",
                "Please sign in to continue.",
                false,
                correlation_id,
            ));
        };
        let already_locked = session.locked;
        session.locked = true;
        (session.user.clone(), already_locked)
    };

    if !already_locked {
        let summary = if reason.as_deref() == Some("inactivity") {
            "Locked after inactivity."
        } else {
            "Locked manually."
        };
        if let Ok(pool) = guard::pool(&state, &correlation_id) {
            if let Err(error) = auth::record_lock(pool, &user, summary, &correlation_id).await {
                state.logger().error(
                    "lock_audit_failed",
                    Some(&correlation_id),
                    error.detail.as_deref().unwrap_or("audit write failed"),
                );
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn unlock_session(
    state: State<'_, AppState>,
    password: String,
) -> Result<SessionResult, CommandError> {
    let correlation_id = new_correlation_id();
    let (user_id, locked, inactivity, current_user) = {
        let guard = state.session();
        let Some(session) = guard.as_ref() else {
            return Err(CommandError::new(
                "AUTH_REQUIRED",
                "Please sign in to continue.",
                false,
                correlation_id,
            ));
        };
        (
            session.user.id.clone(),
            session.locked,
            session.inactivity_minutes,
            session.user.clone(),
        )
    };

    if !locked {
        return Ok(SessionResult {
            schema_version: 1,
            session: current_user,
            inactivity_minutes: inactivity,
        });
    }

    let pool = guard::pool(&state, &correlation_id)?;
    match auth::unlock(pool, &user_id, &password, &correlation_id).await {
        Ok(session) => {
            let mut guard = state.session();
            if let Some(state_session) = guard.as_mut() {
                state_session.user = session.clone();
                state_session.locked = false;
                state_session.touch(SystemClock.now_utc());
            }
            Ok(SessionResult {
                schema_version: 1,
                session,
                inactivity_minutes: inactivity,
            })
        }
        Err(error) => {
            let lock_out = error.code == "AUTH_LOCKED";
            if lock_out {
                *state.session() = None;
            }
            Err(CommandError::from_app(
                error,
                correlation_id,
                state.logger(),
            ))
        }
    }
}

#[tauri::command]
pub async fn session_status(state: State<'_, AppState>) -> Result<SessionStatus, CommandError> {
    let now = SystemClock.now_utc();

    let snapshot = {
        let mut guard = state.session();
        match guard.as_mut() {
            None => None,
            Some(session) => {
                if !session.locked && session.is_expired(now) {
                    session.locked = true;
                    Some((session.user.clone(), true, session.inactivity_minutes))
                } else {
                    Some((
                        session.user.clone(),
                        session.locked,
                        session.inactivity_minutes,
                    ))
                }
            }
        }
    };

    match snapshot {
        Some((user, locked, inactivity)) => Ok(SessionStatus {
            schema_version: 1,
            authenticated: true,
            locked,
            user: Some(user),
            inactivity_minutes: inactivity,
        }),
        None => {
            let inactivity = match state.pool() {
                Some(pool) => settings::get_i64(
                    pool,
                    "security.inactivityMinutes",
                    DEFAULT_INACTIVITY_MINUTES,
                )
                .await
                .unwrap_or(DEFAULT_INACTIVITY_MINUTES),
                None => DEFAULT_INACTIVITY_MINUTES,
            };
            Ok(SessionStatus {
                schema_version: 1,
                authenticated: false,
                locked: false,
                user: None,
                inactivity_minutes: inactivity,
            })
        }
    }
}

#[tauri::command]
pub async fn change_password(
    state: State<'_, AppState>,
    current_password: String,
    new_password: String,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let user = guard::require(&state, None, &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    auth::change_password(
        pool,
        &user,
        &current_password,
        &new_password,
        &correlation_id,
    )
    .await
    .map_err(|error| CommandError::from_app(error, correlation_id, state.logger()))
}

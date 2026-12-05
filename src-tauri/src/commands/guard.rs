//! Command authorization guards.
//!
//! Every business command must pass through `require` so authorization is
//! enforced in Rust, not by hiding UI. Session activity and inactivity lock
//! are checked here as well.

use crate::application::auth::SessionUser;
use crate::commands::error::CommandError;
use crate::domain::clock::{Clock, SystemClock};
use crate::AppState;
use sqlx::SqlitePool;

pub fn require(
    state: &AppState,
    permission: Option<&str>,
    correlation_id: &str,
) -> Result<SessionUser, CommandError> {
    match permission {
        Some(permission) => require_any(state, &[permission], correlation_id),
        None => require_any(state, &[], correlation_id),
    }
}

/// Require the session to hold at least one of the listed permissions. The
/// owner bypasses every permission, matching `SessionUser::is_owner`.
pub fn require_any(
    state: &AppState,
    permissions: &[&str],
    correlation_id: &str,
) -> Result<SessionUser, CommandError> {
    let now = SystemClock.now_utc();
    let mut guard = state.session();
    let Some(session) = guard.as_mut() else {
        return Err(CommandError::new(
            "AUTH_REQUIRED",
            "Please sign in to continue.",
            false,
            correlation_id,
        ));
    };

    if session.locked {
        return Err(locked_error(correlation_id));
    }
    if session.is_expired(now) {
        session.locked = true;
        return Err(CommandError::new(
            "AUTH_SESSION_EXPIRED",
            "The app locked after inactivity. Unlock it to continue.",
            false,
            correlation_id,
        ));
    }
    if !permissions.is_empty() {
        let allowed = session.user.is_owner
            || session
                .user
                .permissions
                .iter()
                .any(|held| permissions.iter().any(|permission| held == permission));
        if !allowed {
            state.logger().warn(
                "permission_denied",
                Some(correlation_id),
                &format!(
                    "user={} role={} permissions={}",
                    session.user.username,
                    session.user.role_key,
                    permissions.join(",")
                ),
            );
            return Err(CommandError::new(
                "PERMISSION_DENIED",
                "You do not have permission to do that. Ask the owner or an administrator.",
                false,
                correlation_id,
            ));
        }
    }

    session.touch(now);
    Ok(session.user.clone())
}

pub fn locked_error(correlation_id: &str) -> CommandError {
    CommandError::new(
        "AUTH_LOCKED",
        "The app is locked. Unlock it to continue.",
        false,
        correlation_id,
    )
}

pub fn pool<'a>(state: &'a AppState, correlation_id: &str) -> Result<&'a SqlitePool, CommandError> {
    let Some(pool) = state.pool() else {
        state.logger().warn(
            "database_unavailable",
            Some(correlation_id),
            state.db_problem_detail(),
        );
        return Err(CommandError::new(
            "DATABASE_UNAVAILABLE",
            "The local database is not ready. Please restart the app; if this persists, contact support.",
            true,
            correlation_id,
        ));
    };
    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::auth::SessionState;
    use crate::domain::clock::SystemClock;
    use crate::infrastructure::logging::Logger;
    use std::sync::Mutex;

    fn user(permissions: &[&str]) -> SessionUser {
        SessionUser {
            id: "u1".into(),
            username: "owner".into(),
            display_name: "Owner".into(),
            role_key: "owner".into(),
            role_name: "Owner".into(),
            is_owner: false,
            permissions: permissions
                .iter()
                .map(|value| (*value).to_string())
                .collect(),
        }
    }

    fn state_with(session: Option<SessionState>) -> AppState {
        AppState::new_for_tests(Mutex::new(session), Logger::disabled())
    }

    #[test]
    fn unauthenticated_is_rejected() {
        let state = state_with(None);
        assert!(matches!(
            require(&state, None, "cor-1"),
            Err(error) if error.code == "AUTH_REQUIRED"
        ));
    }

    #[test]
    fn permission_is_enforced_but_owner_bypasses() {
        let mut session = SessionState::new(user(&[]), 15, SystemClock.now_utc());
        let state = state_with(Some(session.clone()));
        assert!(matches!(
            require(&state, Some("users.manage"), "cor-1"),
            Err(error) if error.code == "PERMISSION_DENIED"
        ));

        session.user.is_owner = true;
        let state = state_with(Some(session));
        assert!(require(&state, Some("users.manage"), "cor-1").is_ok());
    }

    #[test]
    fn expired_session_locks_itself() {
        let mut session = SessionState::new(user(&["users.manage"]), 15, SystemClock.now_utc());
        session.last_activity = SystemClock.now_utc() - chrono::Duration::minutes(30);
        let state = state_with(Some(session));
        assert!(matches!(
            require(&state, None, "cor-1"),
            Err(error) if error.code == "AUTH_SESSION_EXPIRED"
        ));
        assert!(state
            .session()
            .as_ref()
            .is_some_and(|session| session.locked));
    }
}

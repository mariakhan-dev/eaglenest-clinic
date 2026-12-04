//! First-run setup, login, lock/unlock, and password changes.

use crate::application::error::AppError;
use crate::domain::auth::{self, normalize_username, LOCKOUT_MINUTES, MAX_FAILED_ATTEMPTS};
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_id;
use crate::repositories::{app_meta, audit, settings, users};
use crate::security::password;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

pub const SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_INACTIVITY_MINUTES: i64 = 15;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionUser {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub role_key: String,
    pub role_name: String,
    pub is_owner: bool,
    pub permissions: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct SessionState {
    pub user: SessionUser,
    pub locked: bool,
    pub last_activity: DateTime<Utc>,
    pub inactivity_minutes: i64,
}

impl SessionState {
    pub fn new(user: SessionUser, inactivity_minutes: i64, now: DateTime<Utc>) -> Self {
        Self {
            user,
            locked: false,
            last_activity: now,
            inactivity_minutes: inactivity_minutes.clamp(1, 120),
        }
    }

    pub fn is_expired(&self, now: DateTime<Utc>) -> bool {
        now - self.last_activity >= Duration::minutes(self.inactivity_minutes)
    }

    pub fn touch(&mut self, now: DateTime<Utc>) {
        self.last_activity = now;
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SetupStatus {
    pub schema_version: u32,
    pub needs_setup: bool,
    pub completed_at: Option<String>,
    pub clinic_name: Option<String>,
    pub user_count: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompleteSetupRequest {
    pub clinic_name: String,
    pub clinic_phone: String,
    pub clinic_address: String,
    pub registration_text: String,
    pub owner_name: String,
    pub username: String,
    pub password: String,
    pub password_confirm: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionStatus {
    pub schema_version: u32,
    pub authenticated: bool,
    pub locked: bool,
    pub user: Option<SessionUser>,
    pub inactivity_minutes: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionResult {
    pub schema_version: u32,
    pub session: SessionUser,
    pub inactivity_minutes: i64,
}

fn session_user(record: users::UserRecord, permissions: Vec<String>) -> SessionUser {
    SessionUser {
        id: record.id,
        username: record.username,
        display_name: record.display_name,
        role_key: record.role_key,
        role_name: record.role_name,
        is_owner: record.is_owner,
        permissions,
    }
}

pub async fn setup_status(pool: &SqlitePool) -> Result<SetupStatus, AppError> {
    let user_count = users::count(pool).await?;
    let completed_at = app_meta::get(pool, app_meta::SETUP_COMPLETED_KEY).await?;
    let clinic_name = settings::get(pool, "clinic.name").await?;

    Ok(SetupStatus {
        schema_version: SCHEMA_VERSION,
        needs_setup: user_count == 0,
        completed_at,
        clinic_name,
        user_count,
    })
}

pub async fn complete_setup(
    pool: &SqlitePool,
    request: CompleteSetupRequest,
    correlation_id: &str,
) -> Result<SessionUser, AppError> {
    let clinic_name = request.clinic_name.trim().to_string();
    let clinic_phone = request.clinic_phone.trim().to_string();
    let clinic_address = request.clinic_address.trim().to_string();
    let registration_text = request.registration_text.trim().to_string();
    let owner_name = request.owner_name.trim().to_string();
    let username = normalize_username(&request.username);

    if let Err(message) = auth::validate_clinic_name(&clinic_name) {
        return Err(AppError::validation(message).field("clinicName", message));
    }
    if let Err(message) = auth::validate_optional_phone(&clinic_phone) {
        return Err(AppError::validation(message).field("clinicPhone", message));
    }
    if clinic_address.chars().count() > 240 {
        return Err(
            AppError::validation("Address must be 240 characters or fewer.")
                .field("clinicAddress", "Address must be 240 characters or fewer."),
        );
    }
    if registration_text.chars().count() > 120 {
        return Err(
            AppError::validation("Registration text must be 120 characters or fewer.").field(
                "registrationText",
                "Registration text must be 120 characters or fewer.",
            ),
        );
    }
    if let Err(message) = auth::validate_display_name(&owner_name) {
        return Err(AppError::validation(message).field("ownerName", message));
    }
    if let Err(message) = auth::validate_username(&username) {
        return Err(AppError::validation(message).field("username", message));
    }
    if let Err(message) = auth::validate_password(&request.password, &username) {
        return Err(AppError::validation(message).field("password", message));
    }
    if request.password != request.password_confirm {
        return Err(AppError::validation("Passwords do not match.")
            .field("passwordConfirm", "Passwords do not match."));
    }

    if users::count(pool).await? > 0 {
        return Err(AppError::new(
            "SETUP_ALREADY_COMPLETE",
            "Setup has already been completed. Sign in instead.",
            false,
        ));
    }

    let owner_role_id = users::role_id_by_key(pool, "owner")
        .await?
        .ok_or_else(|| AppError::internal("owner role missing from seed data"))?;
    let owner_id = new_id();
    let now = SystemClock.now_utc();
    let now_text = to_storage_timestamp(now);
    let password_hash = password::hash_password(&request.password)
        .map_err(|error| AppError::internal(format!("password hash failed: {error}")))?;

    let mut tx = pool.begin().await?;
    if users::count_conn(&mut tx).await? > 0 {
        return Err(AppError::new(
            "SETUP_ALREADY_COMPLETE",
            "Setup has already been completed. Sign in instead.",
            false,
        ));
    }
    users::insert(
        &mut tx,
        &owner_id,
        &username,
        &owner_name,
        &password_hash,
        &owner_role_id,
        true,
        false,
        &now_text,
    )
    .await?;

    for (key, value) in [
        ("clinic.name", clinic_name.as_str()),
        ("clinic.phone", clinic_phone.as_str()),
        ("clinic.address", clinic_address.as_str()),
        ("clinic.registration", registration_text.as_str()),
    ] {
        settings::set(
            &mut tx,
            key,
            value,
            &now_text,
            Some(&owner_id),
            Some(correlation_id),
        )
        .await?;
    }

    app_meta::set(&mut tx, app_meta::SETUP_COMPLETED_KEY, &now_text, &now_text).await?;

    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&owner_id),
            actor_name: &owner_name,
            action: "setup.complete",
            target_type: Some("clinic"),
            target_id: Some(&owner_id),
            outcome: "success",
            summary: "Clinic profile and owner account created.",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;

    tx.commit().await?;

    let permissions = users::permissions_for_role(pool, &owner_role_id).await?;
    let record = users::find_by_id(pool, &owner_id)
        .await?
        .ok_or_else(|| AppError::internal("owner row missing after setup"))?;
    Ok(session_user(record, permissions))
}

pub async fn authenticate(
    pool: &SqlitePool,
    username: &str,
    password_attempt: &str,
    correlation_id: &str,
) -> Result<(SessionUser, i64), AppError> {
    let username = normalize_username(username);
    if username.is_empty() || password_attempt.is_empty() {
        return Err(AppError::new(
            "AUTH_INVALID_CREDENTIALS",
            "Incorrect username or password.",
            false,
        ));
    }

    let now = SystemClock.now_utc();
    let now_text = to_storage_timestamp(now);

    let Some(record) = users::find_by_username(pool, &username).await? else {
        let mut tx = pool.begin().await?;
        audit::insert(
            &mut tx,
            &new_id(),
            &now_text,
            audit::NewAudit {
                actor_user_id: None,
                actor_name: &username,
                action: "auth.login",
                target_type: Some("user"),
                target_id: None,
                outcome: "failure",
                summary: "Unknown username.",
                correlation_id: Some(correlation_id),
            },
        )
        .await?;
        tx.commit().await?;
        return Err(AppError::new(
            "AUTH_INVALID_CREDENTIALS",
            "Incorrect username or password.",
            false,
        ));
    };

    if !record.is_active {
        let mut tx = pool.begin().await?;
        audit::insert(
            &mut tx,
            &new_id(),
            &now_text,
            audit::NewAudit {
                actor_user_id: Some(&record.id),
                actor_name: &record.display_name,
                action: "auth.login",
                target_type: Some("user"),
                target_id: Some(&record.id),
                outcome: "failure",
                summary: "Account is disabled.",
                correlation_id: Some(correlation_id),
            },
        )
        .await?;
        tx.commit().await?;
        return Err(AppError::new(
            "AUTH_DISABLED",
            "This account is disabled. Ask the owner or an administrator to enable it.",
            false,
        ));
    }

    if record
        .locked_until
        .as_deref()
        .is_some_and(|until| is_in_future(until, now))
    {
        return Err(AppError::new(
            "AUTH_LOCKED",
            "Too many failed attempts. Please wait a few minutes and try again.",
            true,
        ));
    }

    if !password::verify_password(password_attempt, &record.password_hash) {
        let attempts = record.failed_attempts + 1;
        let lock_until = if attempts >= MAX_FAILED_ATTEMPTS {
            Some(to_storage_timestamp(
                now + Duration::minutes(LOCKOUT_MINUTES),
            ))
        } else {
            None
        };
        let mut tx = pool.begin().await?;
        users::record_login_failure(
            &mut tx,
            &record.id,
            attempts,
            lock_until.as_deref(),
            &now_text,
        )
        .await?;
        let summary = if lock_until.is_some() {
            "Invalid password; account temporarily locked.".to_string()
        } else {
            format!("Invalid password (attempt {attempts}).")
        };
        audit::insert(
            &mut tx,
            &new_id(),
            &now_text,
            audit::NewAudit {
                actor_user_id: Some(&record.id),
                actor_name: &record.display_name,
                action: "auth.login",
                target_type: Some("user"),
                target_id: Some(&record.id),
                outcome: "failure",
                summary: &summary,
                correlation_id: Some(correlation_id),
            },
        )
        .await?;
        tx.commit().await?;

        return Err(if lock_until.is_some() {
            AppError::new(
                "AUTH_LOCKED",
                "Too many failed attempts. Please wait a few minutes and try again.",
                true,
            )
        } else {
            AppError::new(
                "AUTH_INVALID_CREDENTIALS",
                "Incorrect username or password.",
                false,
            )
        });
    }

    let mut tx = pool.begin().await?;
    users::record_login_success(&mut tx, &record.id, &now_text).await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&record.id),
            actor_name: &record.display_name,
            action: "auth.login",
            target_type: Some("user"),
            target_id: Some(&record.id),
            outcome: "success",
            summary: "Signed in.",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    let permissions = users::permissions_for_role(pool, &record.role_id).await?;
    let inactivity = settings::get_i64(
        pool,
        "security.inactivityMinutes",
        DEFAULT_INACTIVITY_MINUTES,
    )
    .await?;

    Ok((session_user(record, permissions), inactivity))
}

pub async fn unlock(
    pool: &SqlitePool,
    user_id: &str,
    password_attempt: &str,
    correlation_id: &str,
) -> Result<SessionUser, AppError> {
    let record = users::find_by_id(pool, user_id).await?.ok_or_else(|| {
        AppError::required("Your account could not be found. Please sign in again.")
    })?;
    if !record.is_active {
        return Err(AppError::new(
            "AUTH_DISABLED",
            "This account is disabled. Ask the owner or an administrator to enable it.",
            false,
        ));
    }

    let now = SystemClock.now_utc();
    let now_text = to_storage_timestamp(now);

    if !password::verify_password(password_attempt, &record.password_hash) {
        let attempts = record.failed_attempts + 1;
        let lock_until = if attempts >= MAX_FAILED_ATTEMPTS {
            Some(to_storage_timestamp(
                now + Duration::minutes(LOCKOUT_MINUTES),
            ))
        } else {
            None
        };
        let mut tx = pool.begin().await?;
        users::record_login_failure(
            &mut tx,
            &record.id,
            attempts,
            lock_until.as_deref(),
            &now_text,
        )
        .await?;
        audit::insert(
            &mut tx,
            &new_id(),
            &now_text,
            audit::NewAudit {
                actor_user_id: Some(&record.id),
                actor_name: &record.display_name,
                action: "auth.unlock",
                target_type: Some("user"),
                target_id: Some(&record.id),
                outcome: "failure",
                summary: "Invalid password on unlock.",
                correlation_id: Some(correlation_id),
            },
        )
        .await?;
        tx.commit().await?;

        return Err(if lock_until.is_some() {
            AppError::new(
                "AUTH_LOCKED",
                "Too many failed attempts. Please sign in again later.",
                true,
            )
        } else {
            AppError::new("AUTH_INVALID_CREDENTIALS", "Incorrect password.", false)
        });
    }

    let mut tx = pool.begin().await?;
    users::record_login_success(&mut tx, &record.id, &now_text).await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&record.id),
            actor_name: &record.display_name,
            action: "auth.unlock",
            target_type: Some("user"),
            target_id: Some(&record.id),
            outcome: "success",
            summary: "Screen unlocked.",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    let permissions = users::permissions_for_role(pool, &record.role_id).await?;
    Ok(session_user(record, permissions))
}

pub async fn change_password(
    pool: &SqlitePool,
    user: &SessionUser,
    current_password: &str,
    new_password: &str,
    correlation_id: &str,
) -> Result<(), AppError> {
    let record = users::find_by_id(pool, &user.id).await?.ok_or_else(|| {
        AppError::required("Your account could not be found. Please sign in again.")
    })?;

    if !password::verify_password(current_password, &record.password_hash) {
        return Err(AppError::validation("Current password is incorrect.")
            .field("currentPassword", "Current password is incorrect."));
    }
    if let Err(message) = auth::validate_password(new_password, &record.username) {
        return Err(AppError::validation(message).field("newPassword", message));
    }
    if password::verify_password(new_password, &record.password_hash) {
        return Err(
            AppError::validation("New password must differ from the current password.").field(
                "newPassword",
                "New password must differ from the current password.",
            ),
        );
    }

    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let new_hash = password::hash_password(new_password)
        .map_err(|error| AppError::internal(format!("password hash failed: {error}")))?;

    let mut tx = pool.begin().await?;
    users::update_password(&mut tx, &user.id, &new_hash, false, &now_text).await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&user.id),
            actor_name: &user.display_name,
            action: "auth.password.change",
            target_type: Some("user"),
            target_id: Some(&user.id),
            outcome: "success",
            summary: "Password changed.",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn record_logout(
    pool: &SqlitePool,
    user: &SessionUser,
    correlation_id: &str,
) -> Result<(), AppError> {
    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&user.id),
            actor_name: &user.display_name,
            action: "auth.logout",
            target_type: Some("user"),
            target_id: Some(&user.id),
            outcome: "success",
            summary: "Signed out.",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn record_lock(
    pool: &SqlitePool,
    user: &SessionUser,
    reason: &str,
    correlation_id: &str,
) -> Result<(), AppError> {
    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&user.id),
            actor_name: &user.display_name,
            action: "auth.lock",
            target_type: Some("user"),
            target_id: Some(&user.id),
            outcome: "success",
            summary: reason,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

fn is_in_future(value: &str, now: DateTime<Utc>) -> bool {
    DateTime::parse_from_rfc3339(value)
        .map(|parsed| parsed.with_timezone(&Utc) > now)
        .unwrap_or(false)
}

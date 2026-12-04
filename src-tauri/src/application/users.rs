//! User administration and role listing.

use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::auth::{
    normalize_username, validate_display_name, validate_password, validate_username,
};
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_id;
use crate::repositories::{audit, users};
use crate::security::password;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UserDto {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub role_key: String,
    pub role_name: String,
    pub is_owner: bool,
    pub is_active: bool,
    pub must_change_password: bool,
    pub last_login_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RolePermissionDto {
    pub code: String,
    pub scope: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RoleDto {
    pub id: String,
    pub key: String,
    pub name: String,
    pub description: String,
    pub is_system: bool,
    pub permissions: Vec<RolePermissionDto>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserRequest {
    pub username: String,
    pub display_name: String,
    pub role_key: String,
    pub password: String,
    pub password_confirm: String,
}

pub async fn list_users(pool: &SqlitePool) -> Result<Vec<UserDto>, AppError> {
    let rows = users::list(pool).await?;
    Ok(rows
        .into_iter()
        .map(|row| UserDto {
            id: row.id,
            username: row.username,
            display_name: row.display_name,
            role_key: row.role_key,
            role_name: row.role_name,
            is_owner: row.is_owner,
            is_active: row.is_active,
            must_change_password: row.must_change_password,
            last_login_at: row.last_login_at,
            created_at: row.created_at,
        })
        .collect())
}

pub async fn list_roles(pool: &SqlitePool) -> Result<Vec<RoleDto>, AppError> {
    let roles = users::roles(pool).await?;
    let permissions = users::role_permissions(pool).await?;

    Ok(roles
        .into_iter()
        .map(|role| RoleDto {
            permissions: permissions
                .iter()
                .filter(|permission| permission.role_id == role.id)
                .map(|permission| RolePermissionDto {
                    code: permission.code.clone(),
                    scope: permission.scope.clone(),
                })
                .collect(),
            id: role.id,
            key: role.key,
            name: role.name,
            description: role.description,
            is_system: role.is_system,
        })
        .collect())
}

pub async fn create_user(
    pool: &SqlitePool,
    actor: &SessionUser,
    request: CreateUserRequest,
    correlation_id: &str,
) -> Result<UserDto, AppError> {
    let username = normalize_username(&request.username);
    let display_name = request.display_name.trim().to_string();

    if let Err(message) = validate_username(&username) {
        return Err(AppError::validation(message).field("username", message));
    }
    if let Err(message) = validate_display_name(&display_name) {
        return Err(AppError::validation(message).field("displayName", message));
    }
    if let Err(message) = validate_password(&request.password, &username) {
        return Err(AppError::validation(message).field("password", message));
    }
    if request.password != request.password_confirm {
        return Err(AppError::validation("Passwords do not match.")
            .field("passwordConfirm", "Passwords do not match."));
    }
    if request.role_key == "owner" && !actor.is_owner {
        return Err(AppError::denied("Only the owner can create another owner."));
    }

    if users::username_exists(pool, &username).await? {
        return Err(AppError::conflict("That username is already in use.")
            .field("username", "That username is already in use."));
    }

    let role_id = users::role_id_by_key(pool, &request.role_key)
        .await?
        .ok_or_else(|| {
            AppError::validation("Choose a valid role.").field("roleKey", "Choose a valid role.")
        })?;

    let password_hash = password::hash_password(&request.password)
        .map_err(|error| AppError::internal(format!("password hash failed: {error}")))?;

    let user_id = new_id();
    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let is_owner = request.role_key == "owner";

    let mut tx = pool.begin().await?;
    users::insert(
        &mut tx,
        &user_id,
        &username,
        &display_name,
        &password_hash,
        &role_id,
        is_owner,
        false,
        &now_text,
    )
    .await?;
    let summary = format!(
        "Created account '{username}' with role '{}'.",
        request.role_key
    );
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "users.create",
            target_type: Some("user"),
            target_id: Some(&user_id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    let created = users::find_by_id(pool, &user_id)
        .await?
        .ok_or_else(|| AppError::internal("created user row missing"))?;

    Ok(UserDto {
        id: created.id,
        username: created.username,
        display_name: created.display_name,
        role_key: created.role_key,
        role_name: created.role_name,
        is_owner: created.is_owner,
        is_active: created.is_active,
        must_change_password: created.must_change_password,
        last_login_at: None,
        created_at: now_text,
    })
}

pub async fn set_user_active(
    pool: &SqlitePool,
    actor: &SessionUser,
    user_id: &str,
    active: bool,
    correlation_id: &str,
) -> Result<(), AppError> {
    let target = users::find_by_id(pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("That user account no longer exists."))?;

    if target.id == actor.id {
        return Err(AppError::conflict("You cannot disable your own account."));
    }
    if target.is_owner && !actor.is_owner {
        return Err(AppError::denied(
            "Only an owner can change another owner account.",
        ));
    }
    if !active && target.is_owner && target.is_active {
        let owners = users::count_active_owners(pool).await?;
        if owners <= 1 {
            return Err(AppError::conflict(
                "The last active owner cannot be disabled. Create or enable another owner first.",
            ));
        }
    }

    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let changed = users::set_active(&mut tx, &target.id, active, &now_text).await?;
    if changed == 0 {
        return Err(AppError::not_found("That user account no longer exists."));
    }
    let summary = format!(
        "{} account '{}'.",
        if active { "Enabled" } else { "Disabled" },
        target.username
    );
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: if active {
                "users.enable"
            } else {
                "users.disable"
            },
            target_type: Some("user"),
            target_id: Some(&target.id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn reset_user_password(
    pool: &SqlitePool,
    actor: &SessionUser,
    user_id: &str,
    new_password: &str,
    correlation_id: &str,
) -> Result<(), AppError> {
    let target = users::find_by_id(pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("That user account no longer exists."))?;

    if target.is_owner && !actor.is_owner {
        return Err(AppError::denied(
            "Only an owner can reset another owner's password.",
        ));
    }
    if let Err(message) = validate_password(new_password, &target.username) {
        return Err(AppError::validation(message).field("newPassword", message));
    }

    let password_hash = password::hash_password(new_password)
        .map_err(|error| AppError::internal(format!("password hash failed: {error}")))?;
    let now_text = to_storage_timestamp(SystemClock.now_utc());

    let mut tx = pool.begin().await?;
    users::update_password(&mut tx, &target.id, &password_hash, false, &now_text).await?;
    let summary = format!("Reset password for account '{}'.", target.username);
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "users.password.reset",
            target_type: Some("user"),
            target_id: Some(&target.id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

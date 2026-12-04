//! Account, role, and permission SQL.

use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqliteConnection, SqlitePool};

#[derive(Debug, Clone)]
pub struct UserRecord {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub password_hash: String,
    pub role_id: String,
    pub role_key: String,
    pub role_name: String,
    pub is_owner: bool,
    pub is_active: bool,
    pub failed_attempts: i64,
    pub locked_until: Option<String>,
    pub must_change_password: bool,
}

#[derive(Debug, Clone)]
pub struct UserListItem {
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

#[derive(Debug, Clone)]
pub struct RoleRecord {
    pub id: String,
    pub key: String,
    pub name: String,
    pub description: String,
    pub is_system: bool,
}

#[derive(Debug, Clone)]
pub struct RolePermission {
    pub role_id: String,
    pub code: String,
    pub scope: String,
}

impl UserRecord {
    fn from_row(row: &SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            username: row.try_get("username")?,
            display_name: row.try_get("display_name")?,
            password_hash: row.try_get("password_hash")?,
            role_id: row.try_get("role_id")?,
            role_key: row.try_get("role_key")?,
            role_name: row.try_get("role_name")?,
            is_owner: row.try_get::<i64, _>("is_owner")? != 0,
            is_active: row.try_get::<i64, _>("is_active")? != 0,
            failed_attempts: row.try_get("failed_attempts")?,
            locked_until: row.try_get("locked_until")?,
            must_change_password: row.try_get::<i64, _>("must_change_password")? != 0,
        })
    }
}

pub async fn find_by_username(
    pool: &SqlitePool,
    username: &str,
) -> Result<Option<UserRecord>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT u.id, u.username, u.display_name, u.password_hash, u.role_id,
                r.key AS role_key, r.name AS role_name, u.is_owner, u.is_active,
                u.failed_attempts, u.locked_until, u.must_change_password
         FROM users u
         JOIN roles r ON r.id = u.role_id
         WHERE u.username = ? COLLATE NOCASE",
    )
    .bind(username)
    .fetch_optional(pool)
    .await?;

    row.as_ref().map(UserRecord::from_row).transpose()
}

pub async fn permissions_for_role(
    pool: &SqlitePool,
    role_id: &str,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT permission_code FROM role_permissions WHERE role_id = ? ORDER BY permission_code",
    )
    .bind(role_id)
    .fetch_all(pool)
    .await
}

pub async fn list(pool: &SqlitePool) -> Result<Vec<UserListItem>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT u.id, u.username, u.display_name, r.key AS role_key, r.name AS role_name,
                u.is_owner, u.is_active, u.must_change_password, u.last_login_at, u.created_at
         FROM users u
         JOIN roles r ON r.id = u.role_id
         ORDER BY u.is_owner DESC, u.is_active DESC, u.display_name COLLATE NOCASE",
    )
    .fetch_all(pool)
    .await?;

    rows.iter()
        .map(|row| {
            Ok(UserListItem {
                id: row.try_get("id")?,
                username: row.try_get("username")?,
                display_name: row.try_get("display_name")?,
                role_key: row.try_get("role_key")?,
                role_name: row.try_get("role_name")?,
                is_owner: row.try_get::<i64, _>("is_owner")? != 0,
                is_active: row.try_get::<i64, _>("is_active")? != 0,
                must_change_password: row.try_get::<i64, _>("must_change_password")? != 0,
                last_login_at: row.try_get("last_login_at")?,
                created_at: row.try_get("created_at")?,
            })
        })
        .collect()
}

pub async fn roles(pool: &SqlitePool) -> Result<Vec<RoleRecord>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, key, name, description, is_system FROM roles ORDER BY is_system DESC, name",
    )
    .fetch_all(pool)
    .await?;

    rows.iter()
        .map(|row| {
            Ok(RoleRecord {
                id: row.try_get("id")?,
                key: row.try_get("key")?,
                name: row.try_get("name")?,
                description: row.try_get("description")?,
                is_system: row.try_get::<i64, _>("is_system")? != 0,
            })
        })
        .collect()
}

pub async fn role_permissions(pool: &SqlitePool) -> Result<Vec<RolePermission>, sqlx::Error> {
    let rows = sqlx::query("SELECT role_id, permission_code, scope FROM role_permissions")
        .fetch_all(pool)
        .await?;

    rows.iter()
        .map(|row| {
            Ok(RolePermission {
                role_id: row.try_get("role_id")?,
                code: row.try_get("permission_code")?,
                scope: row.try_get("scope")?,
            })
        })
        .collect()
}

pub async fn role_id_by_key(pool: &SqlitePool, key: &str) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM roles WHERE key = ?")
        .bind(key)
        .fetch_optional(pool)
        .await
}

pub async fn count_conn(conn: &mut SqliteConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(conn)
        .await
}

pub async fn count(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await
}

pub async fn count_active(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE is_active = 1")
        .fetch_one(pool)
        .await
}

pub async fn count_active_owners(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE is_owner = 1 AND is_active = 1")
        .fetch_one(pool)
        .await
}

pub async fn username_exists(pool: &SqlitePool, username: &str) -> Result<bool, sqlx::Error> {
    let found: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE username = ? COLLATE NOCASE")
            .bind(username)
            .fetch_one(pool)
            .await?;
    Ok(found > 0)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert(
    conn: &mut SqliteConnection,
    id: &str,
    username: &str,
    display_name: &str,
    password_hash: &str,
    role_id: &str,
    is_owner: bool,
    must_change_password: bool,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO users
            (id, username, display_name, password_hash, role_id, is_owner,
             is_active, failed_attempts, must_change_password, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, 1, 0, ?, ?, ?)",
    )
    .bind(id)
    .bind(username)
    .bind(display_name)
    .bind(password_hash)
    .bind(role_id)
    .bind(i64::from(is_owner))
    .bind(i64::from(must_change_password))
    .bind(now)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn record_login_success(
    conn: &mut SqliteConnection,
    user_id: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE users
         SET failed_attempts = 0, locked_until = NULL, last_login_at = ?, updated_at = ?
         WHERE id = ?",
    )
    .bind(now)
    .bind(now)
    .bind(user_id)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn record_login_failure(
    conn: &mut SqliteConnection,
    user_id: &str,
    failed_attempts: i64,
    locked_until: Option<&str>,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE users SET failed_attempts = ?, locked_until = ?, updated_at = ? WHERE id = ?",
    )
    .bind(failed_attempts)
    .bind(locked_until)
    .bind(now)
    .bind(user_id)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn set_active(
    conn: &mut SqliteConnection,
    user_id: &str,
    active: bool,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("UPDATE users SET is_active = ?, updated_at = ? WHERE id = ?")
        .bind(i64::from(active))
        .bind(now)
        .bind(user_id)
        .execute(conn)
        .await?;
    Ok(result.rows_affected())
}

pub async fn update_password(
    conn: &mut SqliteConnection,
    user_id: &str,
    password_hash: &str,
    must_change_password: bool,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE users
         SET password_hash = ?, must_change_password = ?, failed_attempts = 0,
             locked_until = NULL, updated_at = ?
         WHERE id = ?",
    )
    .bind(password_hash)
    .bind(i64::from(must_change_password))
    .bind(now)
    .bind(user_id)
    .execute(conn)
    .await?;
    Ok(result.rows_affected())
}

pub async fn find_by_id(
    pool: &SqlitePool,
    user_id: &str,
) -> Result<Option<UserRecord>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT u.id, u.username, u.display_name, u.password_hash, u.role_id,
                r.key AS role_key, r.name AS role_name, u.is_owner, u.is_active,
                u.failed_attempts, u.locked_until, u.must_change_password
         FROM users u
         JOIN roles r ON r.id = u.role_id
         WHERE u.id = ?",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    row.as_ref().map(UserRecord::from_row).transpose()
}

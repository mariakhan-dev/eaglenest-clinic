//! End-to-end use-case tests against a real migrated SQLite database.

use crate::application::auth::{self, CompleteSetupRequest};
use crate::application::dashboard;
use crate::application::settings::{self, UpdateClinicProfileRequest};
use crate::application::users::{self, CreateUserRequest};
use crate::infrastructure::db;
use sqlx::SqlitePool;

fn setup_request() -> CompleteSetupRequest {
    CompleteSetupRequest {
        clinic_name: "EagleNest Clinic".into(),
        clinic_phone: "+92 300 1234567".into(),
        clinic_address: "12 Mall Road, Lahore".into(),
        registration_text: "PMDC-12345".into(),
        owner_name: "Dr Ayesha Khan".into(),
        username: "owner".into(),
        password: "Clinic2026!".into(),
        password_confirm: "Clinic2026!".into(),
    }
}

async fn fresh_pool() -> (tempfile::TempDir, SqlitePool) {
    let temp = tempfile::tempdir().unwrap();
    let pool = db::initialize(&temp.path().join("clinic.db"))
        .await
        .unwrap();
    (temp, pool)
}

async fn seeded_pool() -> (tempfile::TempDir, SqlitePool, auth::SessionUser) {
    let (temp, pool) = fresh_pool().await;
    let owner = auth::complete_setup(&pool, setup_request(), "cor-setup")
        .await
        .unwrap();
    (temp, pool, owner)
}

#[tokio::test]
async fn setup_is_one_time_and_seeds_profile_audit_and_history() {
    let (_temp, pool) = fresh_pool().await;

    let status = auth::setup_status(&pool).await.unwrap();
    assert!(status.needs_setup);
    assert_eq!(status.user_count, 0);

    let owner = auth::complete_setup(&pool, setup_request(), "cor-setup")
        .await
        .unwrap();
    assert_eq!(owner.username, "owner");
    assert!(owner.is_owner);
    assert!(owner.permissions.iter().any(|p| p == "users.manage"));

    let status = auth::setup_status(&pool).await.unwrap();
    assert!(!status.needs_setup);
    assert_eq!(status.user_count, 1);
    assert_eq!(status.clinic_name.as_deref(), Some("EagleNest Clinic"));
    assert!(status.completed_at.is_some());

    let audit_total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(audit_total, 1);

    let history_total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM settings_history")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(history_total, 4);

    let second = auth::complete_setup(&pool, setup_request(), "cor-setup-2").await;
    assert_eq!(second.unwrap_err().code, "SETUP_ALREADY_COMPLETE");
}

#[tokio::test]
async fn five_failed_attempts_lock_the_account() {
    let (_temp, pool, _owner) = seeded_pool().await;

    for attempt in 1..=5 {
        let result = auth::authenticate(&pool, "owner", "WrongPass1", "cor-login").await;
        let error = result.unwrap_err();
        if attempt < 5 {
            assert_eq!(error.code, "AUTH_INVALID_CREDENTIALS");
        } else {
            assert_eq!(error.code, "AUTH_LOCKED");
        }
    }

    let correct = auth::authenticate(&pool, "owner", "Clinic2026!", "cor-login").await;
    assert_eq!(correct.unwrap_err().code, "AUTH_LOCKED");
}

#[tokio::test]
async fn successful_login_resets_failures_and_returns_permissions() {
    let (_temp, pool, _owner) = seeded_pool().await;

    let _ = auth::authenticate(&pool, "owner", "WrongPass1", "cor-login").await;
    let (session, inactivity) = auth::authenticate(&pool, "owner", "Clinic2026!", "cor-login")
        .await
        .unwrap();
    assert_eq!(session.username, "owner");
    assert_eq!(inactivity, 15);
    assert!(session.permissions.iter().any(|p| p == "audit.view"));

    let failed: i64 =
        sqlx::query_scalar("SELECT failed_attempts FROM users WHERE username = 'owner'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(failed, 0);
}

#[tokio::test]
async fn audit_log_rejects_update_and_delete() {
    let (_temp, pool, _owner) = seeded_pool().await;

    let update = sqlx::query("UPDATE audit_log SET summary = 'tampered'")
        .execute(&pool)
        .await;
    assert!(update.is_err());

    let delete = sqlx::query("DELETE FROM audit_log").execute(&pool).await;
    assert!(delete.is_err());
}

#[tokio::test]
async fn clinic_profile_update_records_history_and_audit() {
    let (_temp, pool, owner) = seeded_pool().await;

    let updated = settings::update_clinic_profile(
        &pool,
        &owner,
        UpdateClinicProfileRequest {
            name: "EagleNest Family Clinic".into(),
            phone: "+92 300 7654321".into(),
            address: "45 Gulberg, Lahore".into(),
            registration_text: "PMDC-12345".into(),
        },
        "cor-settings",
    )
    .await
    .unwrap();
    assert_eq!(updated.name, "EagleNest Family Clinic");

    let name: String = sqlx::query_scalar("SELECT value FROM settings WHERE key = 'clinic.name'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(name, "EagleNest Family Clinic");

    let history: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM settings_history WHERE key = 'clinic.name'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(history, 2);

    let audit: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'settings.clinic.update'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audit, 1);
}

#[tokio::test]
async fn owner_account_cannot_disable_itself() {
    let (_temp, pool, owner) = seeded_pool().await;

    let error = users::set_user_active(&pool, &owner, &owner.id, false, "cor-users")
        .await
        .unwrap_err();
    assert_eq!(error.code, "CONFLICT");

    let active: i64 = sqlx::query_scalar("SELECT is_active FROM users WHERE id = ?")
        .bind(&owner.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(active, 1);
}

#[tokio::test]
async fn created_user_can_sign_in_and_password_change_takes_effect() {
    let (_temp, pool, owner) = seeded_pool().await;

    let created = users::create_user(
        &pool,
        &owner,
        CreateUserRequest {
            username: "front.desk".into(),
            display_name: "Front Desk".into(),
            role_key: "receptionist".into(),
            password: "DeskPass2026".into(),
            password_confirm: "DeskPass2026".into(),
        },
        "cor-users",
    )
    .await
    .unwrap();
    assert_eq!(created.role_key, "receptionist");

    let (session, _) = auth::authenticate(&pool, "front.desk", "DeskPass2026", "cor-login")
        .await
        .unwrap();
    assert!(!session.is_owner);
    assert!(session.permissions.iter().any(|p| p == "patients.create"));

    auth::change_password(
        &pool,
        &session,
        "DeskPass2026",
        "FrontDesk2027",
        "cor-password",
    )
    .await
    .unwrap();

    assert!(
        auth::authenticate(&pool, "front.desk", "DeskPass2026", "cor-login")
            .await
            .is_err()
    );
    assert!(
        auth::authenticate(&pool, "front.desk", "FrontDesk2027", "cor-login")
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn dashboard_uses_real_rows() {
    let (_temp, pool, owner) = seeded_pool().await;

    let summary = dashboard::summary(&pool, &owner, "0.1.0").await.unwrap();
    assert_eq!(summary.clinic_name, "EagleNest Clinic");
    assert_eq!(summary.user_count, 1);
    assert_eq!(summary.owner_count, 1);
    assert_eq!(summary.audit_total, 1);
    assert_eq!(summary.db_schema, 2);
    assert_eq!(summary.recent_audit.len(), 1);
}

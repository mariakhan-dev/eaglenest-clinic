//! End-to-end use-case tests against a real migrated SQLite database.

use crate::application::auth::{self, CompleteSetupRequest};
use crate::application::settings::{self, UpdateClinicProfileRequest};
use crate::application::users::{self, CreateUserRequest};
use crate::application::{appointments, dashboard, patients};
use crate::infrastructure::db;
use sqlx::SqlitePool;

fn setup_request() -> CompleteSetupRequest {
    CompleteSetupRequest {
        clinic_name: "EagleNest Clinic".into(),
        clinic_phone: "+92 300 1234567".into(),
        clinic_address: "12 Mall Road, Lahore".into(),
        registration_text: "PMDC-12345".into(),
        owner_name: "Dr Maria Khan".into(),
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
    assert_eq!(summary.db_schema, 11);
    assert_eq!(summary.recent_audit.len(), 1);
}

fn patient_request(full_name: &str, phone: &str) -> patients::CreatePatientRequest {
    patients::CreatePatientRequest {
        full_name: full_name.into(),
        phone: phone.into(),
        gender: "female".into(),
        date_of_birth: "1990-04-12".into(),
        guardian_name: String::new(),
        address: "12 Mall Road, Lahore".into(),
        notes: String::new(),
    }
}

fn today_text() -> String {
    use crate::domain::clock::Clock;
    crate::domain::scheduling::clinic_today(crate::domain::clock::SystemClock.now_utc())
}

fn tomorrow_text() -> String {
    let today = chrono::NaiveDate::parse_from_str(&today_text(), "%Y-%m-%d").unwrap();
    (today + chrono::Duration::days(1))
        .format("%Y-%m-%d")
        .to_string()
}

#[tokio::test]
async fn patient_registration_allocates_numbers_alerts_and_archive() {
    let (_temp, pool, owner) = seeded_pool().await;

    let first = patients::create_patient(
        &pool,
        &owner,
        patient_request("Maria Bibi", "+92 300 1111111"),
        "cor-patient-1",
    )
    .await
    .unwrap();
    assert_eq!(first.patient_number, "P-1001");
    assert_eq!(first.age, Some(36));

    let second = patients::create_patient(
        &pool,
        &owner,
        patient_request("Bilal Ahmed", "+92 300 2222222"),
        "cor-patient-2",
    )
    .await
    .unwrap();
    assert_eq!(second.patient_number, "P-1002");

    let matches = patients::list_patients(&pool, Some("Maria"), false, 50)
        .await
        .unwrap();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].id, first.id);

    let alert = patients::add_patient_alert(
        &pool,
        &owner,
        &first.id,
        patients::AddAlertRequest {
            kind: "allergy".into(),
            text: "Penicillin".into(),
        },
        "cor-alert",
    )
    .await
    .unwrap();
    assert_eq!(alert.kind, "allergy");

    let detail = patients::get_patient(&pool, &first.id).await.unwrap();
    assert_eq!(detail.alerts.len(), 1);

    patients::set_patient_archived(&pool, &owner, &first.id, true, "cor-archive")
        .await
        .unwrap();
    let visible = patients::list_patients(&pool, None, false, 50)
        .await
        .unwrap();
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].id, second.id);
    let all = patients::list_patients(&pool, None, true, 50)
        .await
        .unwrap();
    assert_eq!(all.len(), 2);

    let audit_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action IN ('patients.create', 'patients.alert.add', 'patients.archive')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audit_count, 4);
}

#[tokio::test]
async fn appointment_booking_check_in_and_queue_lifecycle() {
    let (_temp, pool, owner) = seeded_pool().await;
    let patient = patients::create_patient(
        &pool,
        &owner,
        patient_request("Queue Patient", "+92 300 3333333"),
        "cor-patient",
    )
    .await
    .unwrap();

    let appointment = appointments::create_appointment(
        &pool,
        &owner,
        appointments::CreateAppointmentRequest {
            patient_id: patient.id.clone(),
            doctor_id: owner.id.clone(),
            service_date: today_text(),
            start_time: "09:30".into(),
            duration_minutes: 15,
            appointment_type: "Consultation".into(),
            reason: "Fever".into(),
        },
        "cor-appointment",
    )
    .await
    .unwrap();
    assert_eq!(appointment.status, "booked");
    assert!(appointment.token_number.is_none());

    let duplicate = appointments::create_appointment(
        &pool,
        &owner,
        appointments::CreateAppointmentRequest {
            patient_id: patient.id.clone(),
            doctor_id: owner.id.clone(),
            service_date: today_text(),
            start_time: "10:30".into(),
            duration_minutes: 15,
            appointment_type: "Consultation".into(),
            reason: String::new(),
        },
        "cor-duplicate",
    )
    .await;
    assert!(matches!(duplicate, Err(error) if error.code == "CONFLICT"));

    let checked_in =
        appointments::check_in_appointment(&pool, &owner, &appointment.id, "cor-check-in")
            .await
            .unwrap();
    assert_eq!(checked_in.status, "waiting");
    assert_eq!(checked_in.token_number, Some(1));

    let called = appointments::set_appointment_status(
        &pool,
        &owner,
        &appointment.id,
        "called",
        "",
        "cor-called",
    )
    .await
    .unwrap();
    assert_eq!(called.status, "called");

    appointments::set_appointment_status(
        &pool,
        &owner,
        &appointment.id,
        "in_consultation",
        "",
        "cor-start",
    )
    .await
    .unwrap();
    let completed = appointments::set_appointment_status(
        &pool,
        &owner,
        &appointment.id,
        "completed",
        "",
        "cor-complete",
    )
    .await
    .unwrap();
    assert_eq!(completed.status, "completed");

    let queue = appointments::get_queue(&pool, None).await.unwrap();
    assert_eq!(queue.completed, 1);
    assert_eq!(queue.entries.len(), 1);

    let walk_in = appointments::create_walk_in(
        &pool,
        &owner,
        appointments::WalkInRequest {
            patient_id: patient.id.clone(),
            doctor_id: owner.id.clone(),
            appointment_type: "Walk-in".into(),
            reason: String::new(),
        },
        "cor-walk-in",
    )
    .await
    .unwrap();
    assert_eq!(walk_in.status, "waiting");
    assert_eq!(walk_in.token_number, Some(2));

    let events: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM appointment_events WHERE appointment_id = ?")
            .bind(&appointment.id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(events, 5);
}

#[tokio::test]
async fn reschedule_appends_history_and_requires_reasons_for_cancellation() {
    let (_temp, pool, owner) = seeded_pool().await;
    let patient = patients::create_patient(
        &pool,
        &owner,
        patient_request("Reschedule Patient", "+92 300 4444444"),
        "cor-patient",
    )
    .await
    .unwrap();

    let appointment = appointments::create_appointment(
        &pool,
        &owner,
        appointments::CreateAppointmentRequest {
            patient_id: patient.id.clone(),
            doctor_id: owner.id.clone(),
            service_date: today_text(),
            start_time: "11:00".into(),
            duration_minutes: 20,
            appointment_type: "Consultation".into(),
            reason: String::new(),
        },
        "cor-appointment",
    )
    .await
    .unwrap();

    let rescheduled = appointments::reschedule_appointment(
        &pool,
        &owner,
        &appointment.id,
        appointments::RescheduleRequest {
            service_date: tomorrow_text(),
            start_time: "12:00".into(),
            duration_minutes: 20,
        },
        "cor-reschedule",
    )
    .await
    .unwrap();
    assert_eq!(rescheduled.start_time, "12:00");
    assert_eq!(rescheduled.service_date, tomorrow_text());

    let note: String = sqlx::query_scalar(
        "SELECT note FROM appointment_events WHERE appointment_id = ? AND event_type = 'reschedule'",
    )
    .bind(&appointment.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(note.contains("11:00 ->"));

    let missing_reason = appointments::set_appointment_status(
        &pool,
        &owner,
        &appointment.id,
        "cancelled",
        "",
        "cor-cancel",
    )
    .await;
    assert!(matches!(missing_reason, Err(error) if error.code == "VALIDATION_FAILED"));

    let cancelled = appointments::set_appointment_status(
        &pool,
        &owner,
        &appointment.id,
        "cancelled",
        "Patient called to cancel",
        "cor-cancel",
    )
    .await
    .unwrap();
    assert_eq!(cancelled.status, "cancelled");
}

#[tokio::test]
async fn patient_update_changes_details_and_writes_audit() {
    let (_temp, pool, owner) = seeded_pool().await;

    let created = patients::create_patient(
        &pool,
        &owner,
        patient_request("Maria Bibi", "+92 300 1111111"),
        "cor-create",
    )
    .await
    .unwrap();

    let updated = patients::update_patient(
        &pool,
        &owner,
        &created.id,
        patients::CreatePatientRequest {
            full_name: "Maria Khan".into(),
            phone: "+92 300 9999999".into(),
            gender: "female".into(),
            date_of_birth: "1990-04-12".into(),
            guardian_name: "Imran Khan".into(),
            address: "Mall Road, Lahore".into(),
            notes: "Updated details".into(),
        },
        "cor-update",
    )
    .await
    .unwrap();

    assert_eq!(updated.full_name, "Maria Khan");
    assert_eq!(updated.phone.as_deref(), Some("+92 300 9999999"));
    assert_eq!(updated.guardian_name.as_deref(), Some("Imran Khan"));

    let events = crate::repositories::audit::list(&pool, Some("patients.update"), None, 10)
        .await
        .unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].action, "patients.update");
    assert_eq!(events[0].target_id.as_deref(), Some(created.id.as_str()));
}

#[tokio::test]
async fn encounter_draft_finalize_amend_and_followup_are_audited() {
    let (_temp, pool, owner) = seeded_pool().await;
    let patient = patients::create_patient(
        &pool,
        &owner,
        patient_request("Encounter Patient", "+92 300 7777777"),
        "cor-patient",
    )
    .await
    .unwrap();
    let appointment = appointments::create_appointment(
        &pool,
        &owner,
        appointments::CreateAppointmentRequest {
            patient_id: patient.id.clone(),
            doctor_id: owner.id.clone(),
            service_date: "2030-01-10".into(),
            start_time: "09:00".into(),
            duration_minutes: 15,
            appointment_type: "Consultation".into(),
            reason: "Fever".into(),
        },
        "cor-appt",
    )
    .await
    .unwrap();
    let checked_in =
        appointments::check_in_appointment(&pool, &owner, &appointment.id, "cor-checkin")
            .await
            .unwrap();
    assert_eq!(checked_in.status, "waiting");

    let draft = crate::application::encounters::save_encounter_draft(
        &pool,
        &owner,
        crate::application::encounters::SaveEncounterDraftRequest {
            encounter_id: None,
            patient_id: patient.id.clone(),
            appointment_id: Some(appointment.id.clone()),
            doctor_id: Some(owner.id.clone()),
            expected_revision: None,
            chief_complaint: "Fever".into(),
            history: "2 days".into(),
            examination: "Warm".into(),
            assessment: "Viral".into(),
            diagnosis: "Viral fever".into(),
            plan: "Rest".into(),
            advice: "Fluids".into(),
            notes: "".into(),
            vitals: crate::domain::encounters::Vitals {
                temperature: "38".into(),
                pulse: "90".into(),
                bp: "120/80".into(),
                spo2: "98".into(),
                weight: "70".into(),
                height: "170".into(),
                bmi: "".into(),
            },
            follow_up_date: Some("2030-01-17".into()),
            follow_up_reason: "Review".into(),
        },
        "cor-enc-create",
    )
    .await
    .unwrap();
    assert_eq!(draft.status, "draft");
    assert_eq!(draft.revision, 1);

    let saved = crate::application::encounters::save_encounter_draft(
        &pool,
        &owner,
        crate::application::encounters::SaveEncounterDraftRequest {
            encounter_id: Some(draft.id.clone()),
            patient_id: patient.id.clone(),
            appointment_id: Some(appointment.id.clone()),
            doctor_id: Some(owner.id.clone()),
            expected_revision: Some(draft.revision),
            chief_complaint: "Fever and cough".into(),
            history: "2 days".into(),
            examination: "Warm".into(),
            assessment: "Viral".into(),
            diagnosis: "Viral fever".into(),
            plan: "Rest".into(),
            advice: "Fluids".into(),
            notes: "".into(),
            vitals: crate::domain::encounters::Vitals {
                temperature: "38".into(),
                pulse: "92".into(),
                bp: "120/80".into(),
                spo2: "98".into(),
                weight: "70".into(),
                height: "170".into(),
                bmi: "".into(),
            },
            follow_up_date: Some("2030-01-17".into()),
            follow_up_reason: "Review".into(),
        },
        "cor-enc-save",
    )
    .await
    .unwrap();
    assert_eq!(saved.revision, 2);

    let finalized = crate::application::encounters::finalize_encounter(
        &pool,
        &owner,
        crate::application::encounters::FinalizeEncounterRequest {
            encounter_id: saved.id.clone(),
            expected_revision: saved.revision,
            complete_appointment: true,
        },
        "cor-enc-final",
    )
    .await
    .unwrap();
    assert_eq!(finalized.status, "finalized");
    assert!(finalized.current_snapshot_id.is_some());

    let snapshots = crate::application::encounters::list_encounter_snapshots(&pool, &finalized.id)
        .await
        .unwrap();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].kind, "finalized");

    let amended = crate::application::encounters::amend_encounter(
        &pool,
        &owner,
        crate::application::encounters::AmendEncounterRequest {
            encounter_id: finalized.id.clone(),
            reason: "Corrected diagnosis".into(),
            chief_complaint: finalized.chief_complaint.clone(),
            history: finalized.history.clone(),
            examination: finalized.examination.clone(),
            assessment: finalized.assessment.clone(),
            diagnosis: "Upper respiratory infection".into(),
            plan: finalized.plan.clone(),
            advice: finalized.advice.clone(),
            notes: finalized.notes.clone(),
            vitals: finalized.vitals.clone(),
            follow_up_date: finalized.follow_up_date.clone(),
            follow_up_reason: finalized.follow_up_reason.clone(),
        },
        "cor-enc-amend",
    )
    .await
    .unwrap();
    assert_eq!(amended.status, "amended");
    let snapshots2 = crate::application::encounters::list_encounter_snapshots(&pool, &amended.id)
        .await
        .unwrap();
    assert_eq!(snapshots2.len(), 2);

    // follow-up created from finalization
    let followups = crate::application::followups::list_follow_ups(&pool, None)
        .await
        .unwrap();
    assert!(followups.iter().any(|f| f.patient_id == patient.id));

    // queue completion
    let appt = crate::repositories::appointments::find_by_id(&pool, &appointment.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(appt.status, "completed");

    let actions: Vec<String> = crate::repositories::audit::list(&pool, None, None, 200)
        .await
        .unwrap()
        .into_iter()
        .map(|r| r.action)
        .collect();
    assert!(actions.iter().any(|a| a == "encounters.create"));
    assert!(actions.iter().any(|a| a == "encounters.autosave"));
    assert!(actions.iter().any(|a| a == "encounters.finalize"));
    assert!(actions.iter().any(|a| a == "encounters.amend"));
}

#[tokio::test]
async fn prescription_draft_finalize_amend_and_print_snapshot() {
    let (_temp, pool, owner) = seeded_pool().await;

    let patient = patients::create_patient(
        &pool,
        &owner,
        patients::CreatePatientRequest {
            full_name: "Bilal Ahmad".into(),
            phone: "+92 321 4445566".into(),
            date_of_birth: "1990-01-01".into(),
            gender: "male".into(),
            guardian_name: "".into(),
            address: "".into(),
            notes: "".into(),
        },
        "cor-rx-patient",
    )
    .await
    .unwrap();
    patients::add_patient_alert(
        &pool,
        &owner,
        &patient.id,
        patients::AddAlertRequest {
            kind: "allergy".into(),
            text: "amoxicillin".into(),
        },
        "cor-rx-alert",
    )
    .await
    .unwrap();

    let appt = appointments::create_appointment(
        &pool,
        &owner,
        appointments::CreateAppointmentRequest {
            patient_id: patient.id.clone(),
            doctor_id: owner.id.clone(),
            service_date: "2030-01-20".into(),
            start_time: "09:00".into(),
            duration_minutes: 15,
            appointment_type: "consultation".into(),
            reason: "Rx".into(),
        },
        "cor-rx-appt",
    )
    .await
    .unwrap();

    let enc = crate::application::encounters::save_encounter_draft(
        &pool,
        &owner,
        crate::application::encounters::SaveEncounterDraftRequest {
            encounter_id: None,
            expected_revision: None,
            patient_id: patient.id.clone(),
            appointment_id: Some(appt.id.clone()),
            doctor_id: Some(owner.id.clone()),
            chief_complaint: "Cough".into(),
            history: "".into(),
            examination: "".into(),
            assessment: "".into(),
            diagnosis: "URI".into(),
            plan: "".into(),
            advice: "".into(),
            notes: "".into(),
            vitals: crate::domain::encounters::Vitals {
                temperature: "".into(),
                pulse: "".into(),
                bp: "".into(),
                spo2: "".into(),
                weight: "".into(),
                height: "".into(),
                bmi: "".into(),
            },
            follow_up_date: None,
            follow_up_reason: "".into(),
        },
        "cor-rx-enc",
    )
    .await
    .unwrap();
    let enc = crate::application::encounters::finalize_encounter(
        &pool,
        &owner,
        crate::application::encounters::FinalizeEncounterRequest {
            encounter_id: enc.id.clone(),
            expected_revision: enc.revision,
            complete_appointment: false,
        },
        "cor-rx-enc-final",
    )
    .await
    .unwrap();

    let med = crate::application::prescriptions::upsert_medicine(
        &pool,
        &owner,
        crate::application::prescriptions::MedicineInput {
            id: None,
            display_name: "Amoxicillin".into(),
            generic_name: "amoxicillin".into(),
            strength: "500mg".into(),
            form: "capsule".into(),
            route: "oral".into(),
            default_instructions: "After food".into(),
            is_favorite: true,
            is_active: true,
            notes: "".into(),
        },
        "cor-rx-med",
    )
    .await
    .unwrap();

    let draft = crate::application::prescriptions::save_prescription_draft(
        &pool,
        &owner,
        crate::application::prescriptions::SavePrescriptionDraftRequest {
            prescription_id: None,
            encounter_id: enc.id.clone(),
            expected_revision: None,
            diagnosis_text: "URI".into(),
            advice: "Rest".into(),
            follow_up_text: "".into(),
            notes: "".into(),
            items: vec![crate::application::prescriptions::PrescriptionItemInput {
                medicine_id: Some(med.id.clone()),
                medicine_name: "Amoxicillin".into(),
                generic_name: "amoxicillin".into(),
                strength: "500mg".into(),
                form: "capsule".into(),
                dose: "1".into(),
                route: "oral".into(),
                frequency: "TDS".into(),
                duration: "5 days".into(),
                quantity: "15".into(),
                timing: "after food".into(),
                instructions: "Complete course".into(),
            }],
        },
        "cor-rx-save",
    )
    .await
    .unwrap();
    assert_eq!(draft.status, "draft");
    assert!(!draft.warnings.is_empty());

    let finalized = crate::application::prescriptions::finalize_prescription(
        &pool,
        &owner,
        crate::application::prescriptions::FinalizePrescriptionRequest {
            prescription_id: draft.id.clone(),
            expected_revision: draft.revision,
        },
        "cor-rx-final",
    )
    .await
    .unwrap();
    assert_eq!(finalized.status, "finalized");
    assert!(finalized
        .prescription_no
        .as_ref()
        .unwrap()
        .starts_with("RX-"));
    assert!(finalized.current_snapshot_id.is_some());

    let snaps =
        crate::application::prescriptions::list_prescription_snapshots(&pool, &finalized.id)
            .await
            .unwrap();
    assert_eq!(snaps.len(), 1);

    let amended = crate::application::prescriptions::amend_prescription(
        &pool,
        &owner,
        crate::application::prescriptions::AmendPrescriptionRequest {
            prescription_id: finalized.id.clone(),
            reason: "Dose corrected".into(),
            diagnosis_text: "URI".into(),
            advice: "Rest".into(),
            follow_up_text: "".into(),
            notes: "".into(),
            items: vec![crate::application::prescriptions::PrescriptionItemInput {
                medicine_id: Some(med.id.clone()),
                medicine_name: "Amoxicillin".into(),
                generic_name: "amoxicillin".into(),
                strength: "500mg".into(),
                form: "capsule".into(),
                dose: "1".into(),
                route: "oral".into(),
                frequency: "BD".into(),
                duration: "5 days".into(),
                quantity: "10".into(),
                timing: "after food".into(),
                instructions: "Corrected".into(),
            }],
        },
        "cor-rx-amend",
    )
    .await
    .unwrap();
    assert_eq!(amended.status, "amended");
    let snaps2 = crate::application::prescriptions::list_prescription_snapshots(&pool, &amended.id)
        .await
        .unwrap();
    assert_eq!(snaps2.len(), 2);

    let print = crate::application::prescriptions::get_prescription_print(&pool, &amended.id)
        .await
        .unwrap();
    assert_eq!(print.prescription.patient_name, "Bilal Ahmad");
    assert!(!print.paper_size.is_empty());
}

#[tokio::test]
async fn investigation_order_result_review_and_document_finalize_are_audited() {
    let (_temp, pool, owner) = seeded_pool().await;
    let patient = patients::create_patient(
        &pool,
        &owner,
        patient_request("Nadia Result", "03002233445"),
        "cor-inv-p",
    )
    .await
    .unwrap();

    let catalog = crate::application::investigations::upsert_catalog(
        &pool,
        &owner,
        crate::application::investigations::CatalogItemInput {
            id: None,
            name: "CBC".into(),
            category: "laboratory".into(),
            code: "CBC".into(),
            default_instruction: "Fasting not required".into(),
            specimen: "Blood".into(),
            is_active: true,
        },
        "cor-inv-cat",
    )
    .await
    .unwrap();

    let order = crate::application::investigations::create_order(
        &pool,
        &owner,
        crate::application::investigations::CreateOrderRequest {
            patient_id: patient.id.clone(),
            encounter_id: None,
            doctor_id: None,
            clinical_indication: "Fever workup".into(),
            notes: "".into(),
            items: vec![crate::domain::investigations::InvestigationItemInput {
                catalog_id: Some(catalog.id.clone()),
                item_name: "CBC".into(),
                instruction: "Morning".into(),
            }],
        },
        "cor-inv-order",
    )
    .await
    .unwrap();
    assert_eq!(order.status, "ordered");
    assert_eq!(order.items.len(), 1);

    crate::application::investigations::add_result(
        &pool,
        &owner,
        crate::application::investigations::AddResultRequest {
            order_id: order.id.clone(),
            item_id: Some(order.items[0].id.clone()),
            summary: "Hb 12.5".into(),
            observed_at: "2030-01-20".into(),
            external_facility: "Lab One".into(),
            notes: "".into(),
            abnormal_flag: "".into(),
            attachment_name: "".into(),
            attachment_path: "".into(),
            attachment_mime: "".into(),
            attachment_size: 0,
            attachment_sha256: "".into(),
        },
        "cor-inv-res",
    )
    .await
    .unwrap();

    let orders = crate::application::investigations::list_orders(&pool, Some(patient.id.clone()))
        .await
        .unwrap();
    assert_eq!(orders[0].status, "result_received");
    assert_eq!(orders[0].results.len(), 1);

    crate::application::investigations::review_order(
        &pool,
        &owner,
        crate::application::investigations::ReviewOrderRequest {
            order_id: order.id.clone(),
        },
        "cor-inv-rev",
    )
    .await
    .unwrap();
    let orders = crate::application::investigations::list_orders(&pool, Some(patient.id.clone()))
        .await
        .unwrap();
    assert_eq!(orders[0].status, "reviewed");
    assert!(orders[0].reviewed_at.is_some());

    let doc = crate::application::investigations::create_document(
        &pool,
        &owner,
        crate::application::investigations::CreateDocumentRequest {
            patient_id: patient.id.clone(),
            encounter_id: None,
            template_id: None,
            kind: "referral".into(),
            title: "Referral Letter".into(),
            body: "Please review Nadia Result.".into(),
        },
        "cor-doc-create",
    )
    .await
    .unwrap();
    assert_eq!(doc.status, "draft");

    crate::application::investigations::finalize_document(
        &pool,
        &owner,
        crate::application::investigations::FinalizeDocumentRequest {
            document_id: doc.id.clone(),
        },
        "cor-doc-final",
    )
    .await
    .unwrap();
    let docs = crate::application::investigations::list_documents(&pool, Some(patient.id.clone()))
        .await
        .unwrap();
    assert_eq!(docs[0].status, "finalized");

    crate::application::investigations::amend_document(
        &pool,
        &owner,
        crate::application::investigations::AmendDocumentRequest {
            document_id: doc.id.clone(),
            reason: "Corrected details".into(),
            body: "Please review Nadia Result urgently.".into(),
        },
        "cor-doc-amend",
    )
    .await
    .unwrap();
    let docs = crate::application::investigations::list_documents(&pool, Some(patient.id.clone()))
        .await
        .unwrap();
    assert_eq!(docs[0].status, "amended");
    assert_eq!(docs[0].revision, 2);
}

#[tokio::test]
async fn invoice_draft_post_payment_allocates_and_balances() {
    let (_temp, pool, owner) = seeded_pool().await;
    let patient = patients::create_patient(
        &pool,
        &owner,
        patient_request("Hassan Billing", "03001112223"),
        "cor-bill-p",
    )
    .await
    .unwrap();

    let svc = crate::application::billing::upsert_service(
        &pool,
        &owner,
        crate::application::billing::ServiceInput {
            id: None,
            name: "Consultation".into(),
            category: "consult".into(),
            code: "CONS".into(),
            default_price_minor: 150000,
            is_active: true,
        },
        "cor-bill-svc",
    )
    .await
    .unwrap();

    let draft = crate::application::billing::save_invoice_draft(
        &pool,
        &owner,
        crate::application::billing::SaveInvoiceDraftRequest {
            invoice_id: None,
            patient_id: patient.id.clone(),
            encounter_id: None,
            notes: "".into(),
            discount_minor: 10000,
            items: vec![crate::domain::billing::InvoiceItemInput {
                service_id: Some(svc.id.clone()),
                description: "Consultation".into(),
                quantity: 1,
                unit_price_minor: 150000,
            }],
        },
        "cor-inv-save",
    )
    .await
    .unwrap();
    assert_eq!(draft.status, "draft");
    assert_eq!(draft.subtotal_minor, 150000);
    assert_eq!(draft.discount_minor, 10000);
    assert_eq!(draft.total_minor, 140000);
    assert_eq!(draft.due_minor, 140000);

    let posted = crate::application::billing::post_invoice(
        &pool,
        &owner,
        crate::application::billing::PostInvoiceRequest {
            invoice_id: draft.id.clone(),
        },
        "cor-inv-post",
    )
    .await
    .unwrap();
    assert_eq!(posted.status, "posted");
    assert!(posted.invoice_no.as_ref().unwrap().starts_with("INV-"));
    assert_eq!(posted.due_minor, 140000);

    let pay = crate::application::billing::receive_payment(
        &pool,
        &owner,
        crate::application::billing::ReceivePaymentRequest {
            patient_id: patient.id.clone(),
            amount_minor: 100000,
            method: "cash".into(),
            notes: "".into(),
            invoice_id: Some(posted.id.clone()),
        },
        "cor-pay",
    )
    .await
    .unwrap();
    assert!(pay.receipt_no.as_ref().unwrap().starts_with("RCP-"));
    assert_eq!(pay.amount_minor, 100000);

    let invoices = crate::application::billing::list_invoices(&pool, Some(patient.id.clone()))
        .await
        .unwrap();
    assert_eq!(invoices[0].paid_minor, 100000);
    assert_eq!(invoices[0].due_minor, 40000);

    let balance = crate::application::billing::get_patient_balance(&pool, patient.id.clone())
        .await
        .unwrap();
    assert_eq!(balance, 40000);
}

#[tokio::test]
async fn expense_and_cash_session_close_with_variance() {
    let (_temp, pool, owner) = seeded_pool().await;
    let cat = crate::application::expenses::upsert_category(
        &pool,
        &owner,
        crate::domain::expenses::ExpenseCategoryInput {
            id: None,
            name: "Utilities".into(),
            is_active: true,
        },
        "cor-exp-cat",
    )
    .await
    .unwrap();
    let session = crate::application::expenses::open_cash_session(
        &pool,
        &owner,
        crate::domain::expenses::OpenCashSessionRequest {
            opening_minor: 50000,
            notes: "day open".into(),
        },
        "cor-cash-open",
    )
    .await
    .unwrap();
    assert_eq!(session.status, "open");

    let patient = patients::create_patient(
        &pool,
        &owner,
        patient_request("Cash Patient", "03009998887"),
        "cor-cash-p",
    )
    .await
    .unwrap();
    let svc = crate::application::billing::upsert_service(
        &pool,
        &owner,
        crate::application::billing::ServiceInput {
            id: None,
            name: "Consult".into(),
            category: "consult".into(),
            code: "C".into(),
            default_price_minor: 100000,
            is_active: true,
        },
        "cor-cash-svc",
    )
    .await
    .unwrap();
    let draft = crate::application::billing::save_invoice_draft(
        &pool,
        &owner,
        crate::application::billing::SaveInvoiceDraftRequest {
            invoice_id: None,
            patient_id: patient.id.clone(),
            encounter_id: None,
            notes: "".into(),
            discount_minor: 0,
            items: vec![crate::domain::billing::InvoiceItemInput {
                service_id: Some(svc.id),
                description: "Consult".into(),
                quantity: 1,
                unit_price_minor: 100000,
            }],
        },
        "cor-cash-inv",
    )
    .await
    .unwrap();
    let posted = crate::application::billing::post_invoice(
        &pool,
        &owner,
        crate::application::billing::PostInvoiceRequest {
            invoice_id: draft.id.clone(),
        },
        "cor-cash-post",
    )
    .await
    .unwrap();
    crate::application::billing::receive_payment(
        &pool,
        &owner,
        crate::application::billing::ReceivePaymentRequest {
            patient_id: patient.id.clone(),
            amount_minor: 100000,
            method: "cash".into(),
            notes: "".into(),
            invoice_id: Some(posted.id),
        },
        "cor-cash-pay",
    )
    .await
    .unwrap();

    let exp = crate::application::expenses::create_expense(
        &pool,
        &owner,
        crate::domain::expenses::CreateExpenseRequest {
            category_id: cat.id.clone(),
            amount_minor: 20000,
            paid_at: "".into(),
            method: "cash".into(),
            payee: "WAPDA".into(),
            reference: "".into(),
            notes: "".into(),
        },
        "cor-exp-create",
    )
    .await
    .unwrap();
    assert_eq!(exp.status, "posted");

    let summary = crate::application::expenses::get_cash_summary(&pool)
        .await
        .unwrap();
    assert_eq!(summary.posted_payments_minor, 100000);
    assert_eq!(summary.posted_expenses_minor, 20000);
    assert_eq!(summary.expected_cash_minor, 130000); // 50000 opening + 100000 - 20000

    let closed = crate::application::expenses::close_cash_session(
        &pool,
        &owner,
        crate::domain::expenses::CloseCashSessionRequest {
            session_id: session.id.clone(),
            counted_minor: 129000,
            close_reason: "End of day".into(),
        },
        "cor-cash-close",
    )
    .await
    .unwrap();
    assert_eq!(closed.status, "closed");
    assert_eq!(closed.expected_minor, Some(130000));
    assert_eq!(closed.counted_minor, Some(129000));
    assert_eq!(closed.variance_minor, Some(-1000));
}

#[tokio::test]
async fn whatsapp_reminder_prepare_and_manual_outcome_is_logged() {
    let (_temp, pool, owner) = seeded_pool().await;
    // create patient with phone
    let patient = patients::create_patient(
        &pool,
        &owner,
        patient_request("Reminder Patient", "03001234567"),
        "cor-wa-p",
    )
    .await
    .unwrap();
    // create follow-up -> creates pending reminder
    let _fu = crate::application::followups::create_follow_up(
        &pool,
        &owner,
        crate::application::followups::CreateFollowUpRequest {
            patient_id: patient.id.clone(),
            doctor_id: None,
            due_date: "2030-01-20".into(),
            reason: "Checkup".into(),
            priority: "normal".into(),
            notes: "".into(),
        },
        "cor-wa-fu",
    )
    .await
    .unwrap();
    let reminders = crate::application::whatsapp::list_reminders(&pool, Some("pending"))
        .await
        .unwrap();
    assert!(!reminders.is_empty());
    let reminder_id = reminders[0]["id"].as_str().unwrap().to_string();

    let prepared = crate::application::whatsapp::prepare_reminder_message(
        &pool,
        &owner,
        crate::domain::whatsapp::PrepareReminderRequest {
            reminder_id: reminder_id.clone(),
            template_id: None,
        },
        "cor-wa-prep",
    )
    .await
    .unwrap();
    assert!(prepared.message.contains("Reminder Patient"));
    assert!(prepared.wa_url.starts_with("https://wa.me/92"));
    assert!(!prepared.message.contains("{{"));

    // mark manually sent (explicit human outcome; no automatic send)
    crate::application::whatsapp::mark_communication(
        &pool,
        &owner,
        crate::domain::whatsapp::MarkCommunicationRequest {
            reminder_id: Some(reminder_id.clone()),
            patient_id: Some(patient.id.clone()),
            template_id: prepared.template_id.clone(),
            phone: prepared.phone.clone(),
            rendered_message: prepared.message.clone(),
            status: "manually_sent".into(),
            reason: "".into(),
        },
        "cor-wa-mark",
    )
    .await
    .unwrap();
    let log = crate::application::whatsapp::list_communication_log(&pool)
        .await
        .unwrap();
    assert!(log.iter().any(|c| c.status == "prepared"));
    assert!(log.iter().any(|c| c.status == "manually_sent"));
    let reminders_after = crate::application::whatsapp::list_reminders(&pool, None)
        .await
        .unwrap();
    let r = reminders_after
        .iter()
        .find(|x| x["id"].as_str() == Some(&reminder_id))
        .unwrap();
    assert_eq!(r["status"].as_str(), Some("manually_sent"));
}

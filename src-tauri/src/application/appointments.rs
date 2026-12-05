//! Appointment booking, check-in, queue transitions, and rescheduling.

use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_id;
use crate::domain::scheduling::{
    can_transition, clinic_time, clinic_today, validate_duration, validate_service_date,
    validate_start_time, validate_status,
};
use crate::repositories::{appointments, audit, followups, patients, users};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppointmentDto {
    pub id: String,
    pub patient_id: String,
    pub patient_number: String,
    pub patient_name: String,
    pub doctor_id: String,
    pub doctor_name: String,
    pub service_date: String,
    pub start_time: String,
    pub duration_minutes: i64,
    pub appointment_type: String,
    pub reason: String,
    pub status: String,
    pub token_number: Option<i64>,
    pub fee_minor: Option<i64>,
    pub checked_in_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StaffDto {
    pub id: String,
    pub display_name: String,
    pub role_name: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QueueDto {
    pub date: String,
    pub waiting: i64,
    pub called: i64,
    pub in_consultation: i64,
    pub completed: i64,
    pub skipped: i64,
    pub entries: Vec<AppointmentDto>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAppointmentRequest {
    pub patient_id: String,
    pub doctor_id: String,
    pub service_date: String,
    pub start_time: String,
    pub duration_minutes: i64,
    pub appointment_type: String,
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkInRequest {
    pub patient_id: String,
    pub doctor_id: String,
    pub appointment_type: String,
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RescheduleRequest {
    pub service_date: String,
    pub start_time: String,
    pub duration_minutes: i64,
}

fn to_dto(row: &appointments::AppointmentRow) -> AppointmentDto {
    AppointmentDto {
        id: row.id.clone(),
        patient_id: row.patient_id.clone(),
        patient_number: row.patient_number.clone(),
        patient_name: row.patient_name.clone(),
        doctor_id: row.doctor_id.clone(),
        doctor_name: row.doctor_name.clone(),
        service_date: row.service_date.clone(),
        start_time: row.start_time.clone(),
        duration_minutes: row.duration_minutes,
        appointment_type: row.appointment_type.clone(),
        reason: row.reason.clone(),
        status: row.status.clone(),
        token_number: row.token_number,
        fee_minor: row.fee_minor,
        checked_in_at: row.checked_in_at.clone(),
        created_at: row.created_at.clone(),
    }
}

fn staff_to_dto(row: &appointments::StaffRow) -> StaffDto {
    StaffDto {
        id: row.id.clone(),
        display_name: row.display_name.clone(),
        role_name: row.role_name.clone(),
    }
}

pub async fn list_staff(pool: &SqlitePool) -> Result<Vec<StaffDto>, AppError> {
    let rows = appointments::list_staff(pool).await?;
    Ok(rows.iter().map(staff_to_dto).collect())
}

pub async fn list_appointments(
    pool: &SqlitePool,
    service_date: Option<&str>,
) -> Result<Vec<AppointmentDto>, AppError> {
    let date = match service_date
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => {
            if let Err(message) = validate_service_date(value) {
                return Err(AppError::validation(message).field("serviceDate", message));
            }
            value.to_string()
        }
        None => clinic_today(SystemClock.now_utc()),
    };
    let rows = appointments::list_by_date(pool, &date).await?;
    Ok(rows.iter().map(to_dto).collect())
}

pub async fn list_appointments_range(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<Vec<AppointmentDto>, AppError> {
    let from = from.trim();
    let to = to.trim();
    if let Err(message) = validate_service_date(from) {
        return Err(AppError::validation(message).field("from", message));
    }
    if let Err(message) = validate_service_date(to) {
        return Err(AppError::validation(message).field("to", message));
    }
    if to < from {
        return Err(
            AppError::validation("The end date must be on or after the start date.")
                .field("to", "The end date must be on or after the start date."),
        );
    }
    let rows = appointments::list_between(pool, from, to).await?;
    Ok(rows.iter().map(to_dto).collect())
}

pub async fn get_queue(
    pool: &SqlitePool,
    service_date: Option<&str>,
) -> Result<QueueDto, AppError> {
    let date = match service_date
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => {
            if let Err(message) = validate_service_date(value) {
                return Err(AppError::validation(message).field("serviceDate", message));
            }
            value.to_string()
        }
        None => clinic_today(SystemClock.now_utc()),
    };
    let rows = appointments::list_queue(pool, &date).await?;
    let entries: Vec<AppointmentDto> = rows.iter().map(to_dto).collect();

    let count = |status: &str| {
        entries
            .iter()
            .filter(|entry| entry.status == status)
            .count() as i64
    };

    Ok(QueueDto {
        date,
        waiting: count("waiting"),
        called: count("called"),
        in_consultation: count("in_consultation"),
        completed: count("completed"),
        skipped: count("skipped"),
        entries,
    })
}

async fn require_patient(
    pool: &SqlitePool,
    patient_id: &str,
) -> Result<patients::PatientRow, AppError> {
    let patient = patients::find_by_id(pool, patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("That patient no longer exists."))?;
    if patient.is_archived {
        return Err(AppError::conflict(
            "That patient is archived. Restore the record first.",
        ));
    }
    Ok(patient)
}

async fn require_staff(pool: &SqlitePool, doctor_id: &str) -> Result<users::UserRecord, AppError> {
    let user = users::find_by_id(pool, doctor_id).await?.ok_or_else(|| {
        AppError::validation("Choose a valid doctor.").field("doctorId", "Choose a valid doctor.")
    })?;
    if !user.is_active {
        return Err(AppError::validation("That account is disabled.")
            .field("doctorId", "That account is disabled."));
    }
    Ok(user)
}

fn require_future_or_today(service_date: &str) -> Result<(), AppError> {
    let today = clinic_today(SystemClock.now_utc());
    if service_date < today.as_str() {
        return Err(
            AppError::validation("The appointment date cannot be in the past.")
                .field("serviceDate", "The appointment date cannot be in the past."),
        );
    }
    Ok(())
}

pub async fn create_appointment(
    pool: &SqlitePool,
    actor: &SessionUser,
    request: CreateAppointmentRequest,
    correlation_id: &str,
) -> Result<AppointmentDto, AppError> {
    let patient = require_patient(pool, &request.patient_id).await?;
    require_staff(pool, &request.doctor_id).await?;

    let service_date = request.service_date.trim().to_string();
    let start_time = request.start_time.trim().to_string();
    if let Err(message) = validate_service_date(&service_date) {
        return Err(AppError::validation(message).field("serviceDate", message));
    }
    require_future_or_today(&service_date)?;
    if let Err(message) = validate_start_time(&start_time) {
        return Err(AppError::validation(message).field("startTime", message));
    }
    if let Err(message) = validate_duration(request.duration_minutes) {
        return Err(AppError::validation(message).field("durationMinutes", message));
    }

    if followups::closure_exists(pool, &service_date).await? {
        return Err(AppError::conflict("The clinic is closed on this date.")
            .field("serviceDate", "The clinic is closed on this date."));
    }
    if followups::leave_exists(pool, &request.doctor_id, &service_date).await? {
        return Err(AppError::conflict(
            "The selected doctor/staff member is on leave on this date.",
        )
        .field("doctorId", "Doctor/staff is on leave on this date."));
    }
    if appointments::has_active_for_patient(
        pool,
        &patient.id,
        &request.doctor_id,
        &service_date,
        None,
    )
    .await?
    {
        return Err(AppError::conflict(
            "This patient already has an active appointment with this doctor on that date.",
        )
        .field(
            "patientId",
            "An active appointment already exists for this date.",
        ));
    }

    let appointment_type = request.appointment_type.trim().to_string();
    let appointment_type = if appointment_type.is_empty() {
        "Consultation".to_string()
    } else {
        appointment_type
    };
    let reason = request.reason.trim().to_string();

    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let appointment_id = new_id();
    let mut tx = pool.begin().await?;
    appointments::insert(
        &mut tx,
        &appointment_id,
        appointments::NewAppointment {
            patient_id: &patient.id,
            doctor_id: &request.doctor_id,
            service_date: &service_date,
            start_time: &start_time,
            duration_minutes: request.duration_minutes,
            appointment_type: &appointment_type,
            reason: &reason,
            status: "booked",
            token_number: None,
            fee_minor: None,
            created_by: &actor.id,
        },
        &now_text,
    )
    .await?;
    appointments::insert_event(
        &mut tx,
        &new_id(),
        &appointment_id,
        "booked",
        None,
        Some("booked"),
        "",
        &actor.id,
        &actor.display_name,
        &now_text,
    )
    .await?;
    // Local reminder job only; no automatic sending.
    let due_at = format!("{}T{}:00+05:00", service_date, start_time);
    let hint = format!(
        "Appointment: {} ({}) {} {}",
        patient.full_name, patient.patient_number, service_date, start_time
    );
    followups::insert_reminder(
        &mut tx,
        &new_id(),
        "appointment",
        &appointment_id,
        &patient.id,
        Some(&request.doctor_id),
        &due_at,
        &hint,
        &now_text,
    )
    .await?;

    let summary = format!(
        "Booked appointment for {} on {service_date} {start_time}.",
        patient.patient_number
    );
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "appointments.create",
            target_type: Some("appointment"),
            target_id: Some(&appointment_id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    let row = appointments::find_by_id(pool, &appointment_id)
        .await?
        .ok_or_else(|| AppError::internal("created appointment row missing"))?;
    Ok(to_dto(&row))
}

pub async fn create_walk_in(
    pool: &SqlitePool,
    actor: &SessionUser,
    request: WalkInRequest,
    correlation_id: &str,
) -> Result<AppointmentDto, AppError> {
    let patient = require_patient(pool, &request.patient_id).await?;
    require_staff(pool, &request.doctor_id).await?;

    let now = SystemClock.now_utc();
    let service_date = clinic_today(now);
    let start_time = clinic_time(now);

    if appointments::has_active_for_patient(
        pool,
        &patient.id,
        &request.doctor_id,
        &service_date,
        None,
    )
    .await?
    {
        return Err(AppError::conflict(
            "This patient is already in the queue or has an active appointment with this doctor today.",
        )
        .field("patientId", "An active appointment already exists for today."));
    }

    let appointment_type = request.appointment_type.trim();
    let appointment_type = if appointment_type.is_empty() {
        "Walk-in"
    } else {
        appointment_type
    };
    let reason = request.reason.trim().to_string();
    let now_text = to_storage_timestamp(now);
    let appointment_id = new_id();

    let mut tx = pool.begin().await?;
    let token = appointments::next_token(&mut tx, &request.doctor_id, &service_date).await?;
    appointments::insert(
        &mut tx,
        &appointment_id,
        appointments::NewAppointment {
            patient_id: &patient.id,
            doctor_id: &request.doctor_id,
            service_date: &service_date,
            start_time: &start_time,
            duration_minutes: 15,
            appointment_type,
            reason: &reason,
            status: "waiting",
            token_number: Some(token),
            fee_minor: None,
            created_by: &actor.id,
        },
        &now_text,
    )
    .await?;
    appointments::insert_event(
        &mut tx,
        &new_id(),
        &appointment_id,
        "walk_in",
        None,
        Some("waiting"),
        "",
        &actor.id,
        &actor.display_name,
        &now_text,
    )
    .await?;

    let summary = format!(
        "Created walk-in token {token} for {}.",
        patient.patient_number
    );
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "queue.walk_in",
            target_type: Some("appointment"),
            target_id: Some(&appointment_id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    let row = appointments::find_by_id(pool, &appointment_id)
        .await?
        .ok_or_else(|| AppError::internal("created appointment row missing"))?;
    Ok(to_dto(&row))
}

pub async fn check_in_appointment(
    pool: &SqlitePool,
    actor: &SessionUser,
    appointment_id: &str,
    correlation_id: &str,
) -> Result<AppointmentDto, AppError> {
    let appointment = appointments::find_by_id(pool, appointment_id)
        .await?
        .ok_or_else(|| AppError::not_found("That appointment no longer exists."))?;

    if matches!(
        appointment.status.as_str(),
        "waiting" | "called" | "in_consultation" | "completed"
    ) {
        return Ok(to_dto(&appointment));
    }
    if appointment.status != "booked" {
        return Err(AppError::conflict(
            "Only booked appointments can be checked in.",
        ));
    }

    if appointments::has_active_for_patient(
        pool,
        &appointment.patient_id,
        &appointment.doctor_id,
        &appointment.service_date,
        Some(&appointment.id),
    )
    .await?
    {
        return Err(AppError::conflict(
            "This patient already has another active appointment with this doctor today.",
        ));
    }

    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let token =
        appointments::next_token(&mut tx, &appointment.doctor_id, &appointment.service_date)
            .await?;
    let changed =
        appointments::check_in(&mut tx, &appointment.id, token, &actor.id, &now_text).await?;
    if changed == 0 {
        return Err(AppError::not_found("That appointment no longer exists."));
    }
    appointments::insert_event(
        &mut tx,
        &new_id(),
        &appointment.id,
        "check_in",
        Some(&appointment.status),
        Some("waiting"),
        "",
        &actor.id,
        &actor.display_name,
        &now_text,
    )
    .await?;

    let summary = format!(
        "Checked in {} with token {token}.",
        appointment.patient_number
    );
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "appointments.check_in",
            target_type: Some("appointment"),
            target_id: Some(&appointment.id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    let row = appointments::find_by_id(pool, appointment_id)
        .await?
        .ok_or_else(|| AppError::not_found("That appointment no longer exists."))?;
    Ok(to_dto(&row))
}

pub async fn set_appointment_status(
    pool: &SqlitePool,
    actor: &SessionUser,
    appointment_id: &str,
    status: &str,
    reason: &str,
    correlation_id: &str,
) -> Result<AppointmentDto, AppError> {
    let appointment = appointments::find_by_id(pool, appointment_id)
        .await?
        .ok_or_else(|| AppError::not_found("That appointment no longer exists."))?;

    let status = status.trim();
    if let Err(message) = validate_status(status) {
        return Err(AppError::validation(message).field("status", message));
    }
    if !can_transition(&appointment.status, status) {
        return Err(AppError::conflict(format!(
            "An appointment cannot move from {} to {}.",
            appointment.status, status
        )));
    }

    let reason = reason.trim().to_string();
    if matches!(status, "cancelled" | "no_show") && reason.is_empty() {
        return Err(
            AppError::validation("A reason is required for this action.")
                .field("reason", "A reason is required for this action."),
        );
    }

    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let changed = appointments::set_status(
        &mut tx,
        &appointment.id,
        status,
        (!reason.is_empty()).then_some(reason.as_str()),
        &actor.id,
        &now_text,
    )
    .await?;
    if changed == 0 {
        return Err(AppError::not_found("That appointment no longer exists."));
    }
    appointments::insert_event(
        &mut tx,
        &new_id(),
        &appointment.id,
        status,
        Some(&appointment.status),
        Some(status),
        &reason,
        &actor.id,
        &actor.display_name,
        &now_text,
    )
    .await?;
    if matches!(status, "cancelled" | "no_show" | "completed" | "skipped") {
        followups::cancel_reminders_for_source(&mut tx, "appointment", &appointment.id, &now_text)
            .await?;
    }

    let summary = format!(
        "Appointment for {} changed from {} to {status}.",
        appointment.patient_number, appointment.status
    );
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "appointments.status",
            target_type: Some("appointment"),
            target_id: Some(&appointment.id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    let row = appointments::find_by_id(pool, appointment_id)
        .await?
        .ok_or_else(|| AppError::not_found("That appointment no longer exists."))?;
    Ok(to_dto(&row))
}

pub async fn reschedule_appointment(
    pool: &SqlitePool,
    actor: &SessionUser,
    appointment_id: &str,
    request: RescheduleRequest,
    correlation_id: &str,
) -> Result<AppointmentDto, AppError> {
    let appointment = appointments::find_by_id(pool, appointment_id)
        .await?
        .ok_or_else(|| AppError::not_found("That appointment no longer exists."))?;
    if appointment.status != "booked" {
        return Err(AppError::conflict(
            "Only a booked appointment can be rescheduled.",
        ));
    }

    let service_date = request.service_date.trim().to_string();
    let start_time = request.start_time.trim().to_string();
    if let Err(message) = validate_service_date(&service_date) {
        return Err(AppError::validation(message).field("serviceDate", message));
    }
    require_future_or_today(&service_date)?;
    if let Err(message) = validate_start_time(&start_time) {
        return Err(AppError::validation(message).field("startTime", message));
    }
    if let Err(message) = validate_duration(request.duration_minutes) {
        return Err(AppError::validation(message).field("durationMinutes", message));
    }

    if followups::closure_exists(pool, &service_date).await? {
        return Err(AppError::conflict("The clinic is closed on this date.")
            .field("serviceDate", "The clinic is closed on this date."));
    }
    if followups::leave_exists(pool, &appointment.doctor_id, &service_date).await? {
        return Err(AppError::conflict(
            "The selected doctor/staff member is on leave on this date.",
        )
        .field("doctorId", "Doctor/staff is on leave on this date."));
    }
    if appointments::has_active_for_patient(
        pool,
        &appointment.patient_id,
        &appointment.doctor_id,
        &service_date,
        Some(&appointment.id),
    )
    .await?
    {
        return Err(AppError::conflict(
            "This patient already has another active appointment with this doctor on that date.",
        ));
    }

    let old = format!("{} {}", appointment.service_date, appointment.start_time);
    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let changed = appointments::reschedule(
        &mut tx,
        &appointment.id,
        &service_date,
        &start_time,
        request.duration_minutes,
        &actor.id,
        &now_text,
    )
    .await?;
    if changed == 0 {
        return Err(AppError::not_found("That appointment no longer exists."));
    }
    appointments::insert_event(
        &mut tx,
        &new_id(),
        &appointment.id,
        "reschedule",
        Some(&appointment.status),
        Some("booked"),
        &format!("{old} -> {service_date} {start_time}"),
        &actor.id,
        &actor.display_name,
        &now_text,
    )
    .await?;

    let summary = format!(
        "Rescheduled appointment for {} to {service_date} {start_time}.",
        appointment.patient_number
    );
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "appointments.reschedule",
            target_type: Some("appointment"),
            target_id: Some(&appointment.id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    let row = appointments::find_by_id(pool, appointment_id)
        .await?
        .ok_or_else(|| AppError::not_found("That appointment no longer exists."))?;
    Ok(to_dto(&row))
}

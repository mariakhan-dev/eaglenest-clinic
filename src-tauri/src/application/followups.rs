//! Follow-ups, clinic closures/leave, and local reminder jobs.

use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::followups::{
    can_transition, validate_due_date, validate_priority, validate_status,
};
use crate::domain::ids::new_id;
use crate::repositories::{audit, followups, patients, users};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FollowUpDto {
    pub id: String,
    pub patient_id: String,
    pub patient_number: String,
    pub patient_name: String,
    pub doctor_id: Option<String>,
    pub doctor_name: Option<String>,
    pub due_date: String,
    pub reason: String,
    pub priority: String,
    pub status: String,
    pub notes: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CreateFollowUpRequest {
    pub patient_id: String,
    pub doctor_id: Option<String>,
    pub due_date: String,
    pub reason: String,
    pub priority: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ClosureDto {
    pub id: String,
    pub closure_date: String,
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AddClosureRequest {
    pub closure_date: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LeaveDto {
    pub id: String,
    pub doctor_id: String,
    pub doctor_name: String,
    pub leave_date: String,
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AddLeaveRequest {
    pub doctor_id: String,
    pub leave_date: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReminderDto {
    pub id: String,
    pub source_type: String,
    pub patient_name: String,
    pub patient_number: String,
    pub doctor_name: Option<String>,
    pub due_at: String,
    pub status: String,
    pub message_hint: String,
}

fn map_follow_up(r: &followups::FollowUpRow) -> FollowUpDto {
    FollowUpDto {
        id: r.id.clone(),
        patient_id: r.patient_id.clone(),
        patient_number: r.patient_number.clone(),
        patient_name: r.patient_name.clone(),
        doctor_id: r.doctor_id.clone(),
        doctor_name: r.doctor_name.clone(),
        due_date: r.due_date.clone(),
        reason: r.reason.clone(),
        priority: r.priority.clone(),
        status: r.status.clone(),
        notes: r.notes.clone(),
        created_at: r.created_at.clone(),
    }
}

pub async fn list_follow_ups(
    pool: &SqlitePool,
    status: Option<&str>,
) -> Result<Vec<FollowUpDto>, AppError> {
    let rows = followups::list(pool, status, 200).await?;
    Ok(rows.iter().map(map_follow_up).collect())
}

pub async fn create_follow_up(
    pool: &SqlitePool,
    actor: &SessionUser,
    request: CreateFollowUpRequest,
    correlation_id: &str,
) -> Result<FollowUpDto, AppError> {
    let patient = patients::find_by_id(pool, &request.patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("That patient record no longer exists."))?;
    let due_date = request.due_date.trim().to_string();
    if let Err(m) = validate_due_date(&due_date) {
        return Err(AppError::validation(m).field("dueDate", m));
    }
    let priority = request.priority.trim().to_lowercase();
    if let Err(m) = validate_priority(&priority) {
        return Err(AppError::validation(m).field("priority", m));
    }
    let doctor_id = request
        .doctor_id
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string);
    if let Some(ref did) = doctor_id {
        let u = users::find_by_id(pool, did).await?.ok_or_else(|| {
            AppError::validation("Choose a valid doctor/staff member.")
                .field("doctorId", "Choose a valid doctor/staff member.")
        })?;
        if !u.is_active {
            return Err(
                AppError::validation("Choose an active doctor/staff member.")
                    .field("doctorId", "Choose an active doctor/staff member."),
            );
        }
    }
    let reason = request.reason.trim().to_string();
    let notes = request.notes.trim().to_string();
    let now = to_storage_timestamp(SystemClock.now_utc());
    let id = new_id();
    let mut tx = pool.begin().await?;
    followups::insert(
        &mut tx,
        &id,
        &patient.id,
        doctor_id.as_deref(),
        None,
        &due_date,
        &reason,
        &priority,
        &notes,
        &actor.id,
        &now,
    )
    .await?;
    // Local reminder job (no automatic sending) - due at 09:00 clinic local time marker stored as date+time string.
    let due_at = format!("{}T09:00:00+05:00", due_date);
    let hint = format!(
        "Follow-up: {} ({}) on {}",
        patient.full_name, patient.patient_number, due_date
    );
    followups::insert_reminder(
        &mut tx,
        &new_id(),
        "follow_up",
        &id,
        &patient.id,
        doctor_id.as_deref(),
        &due_at,
        &hint,
        &now,
    )
    .await?;
    let summary = format!(
        "Created follow-up for {} ({}) on {}.",
        patient.full_name, patient.patient_number, due_date
    );
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "followups.create",
            target_type: Some("follow_up"),
            target_id: Some(&id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    let row = followups::find_by_id(pool, &id)
        .await?
        .ok_or_else(|| AppError::not_found("That follow-up no longer exists."))?;
    Ok(map_follow_up(&row))
}

pub async fn set_follow_up_status(
    pool: &SqlitePool,
    actor: &SessionUser,
    follow_up_id: &str,
    status: &str,
    correlation_id: &str,
) -> Result<FollowUpDto, AppError> {
    let row = followups::find_by_id(pool, follow_up_id)
        .await?
        .ok_or_else(|| AppError::not_found("That follow-up no longer exists."))?;
    let status = status.trim();
    if let Err(m) = validate_status(status) {
        return Err(AppError::validation(m).field("status", m));
    }
    if !can_transition(&row.status, status) {
        return Err(AppError::conflict(format!(
            "A follow-up cannot move from {} to {}.",
            row.status, status
        )));
    }
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    followups::set_status(&mut tx, &row.id, status, None, None, &actor.id, &now).await?;
    if matches!(status, "completed" | "cancelled" | "missed") {
        followups::cancel_reminders_for_source(&mut tx, "follow_up", &row.id, &now).await?;
    }
    let summary = format!(
        "Follow-up for {} changed from {} to {}.",
        row.patient_number, row.status, status
    );
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "followups.status",
            target_type: Some("follow_up"),
            target_id: Some(&row.id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    let updated = followups::find_by_id(pool, follow_up_id)
        .await?
        .ok_or_else(|| AppError::not_found("That follow-up no longer exists."))?;
    Ok(map_follow_up(&updated))
}

pub async fn list_closures(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<Vec<ClosureDto>, AppError> {
    Ok(followups::list_closures(pool, from, to)
        .await?
        .into_iter()
        .map(|r| ClosureDto {
            id: r.id,
            closure_date: r.closure_date,
            reason: r.reason,
        })
        .collect())
}
pub async fn add_closure(
    pool: &SqlitePool,
    actor: &SessionUser,
    request: AddClosureRequest,
    correlation_id: &str,
) -> Result<ClosureDto, AppError> {
    let date = request.closure_date.trim().to_string();
    chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d").map_err(|_| {
        AppError::validation("Enter the closure date as YYYY-MM-DD.")
            .field("closureDate", "Enter the closure date as YYYY-MM-DD.")
    })?;
    let reason = request.reason.trim().to_string();
    let now = to_storage_timestamp(SystemClock.now_utc());
    let id = new_id();
    let mut tx = pool.begin().await?;
    followups::insert_closure(&mut tx, &id, &date, &reason, &actor.id, &now).await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "schedule.closure.add",
            target_type: Some("clinic_closure"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!("Added clinic closure for {}.", date),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(ClosureDto {
        id,
        closure_date: date,
        reason,
    })
}

pub async fn list_leaves(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<Vec<LeaveDto>, AppError> {
    Ok(followups::list_leave(pool, from, to)
        .await?
        .into_iter()
        .map(|r| LeaveDto {
            id: r.id,
            doctor_id: r.doctor_id,
            doctor_name: r.doctor_name,
            leave_date: r.leave_date,
            reason: r.reason,
        })
        .collect())
}
pub async fn add_leave(
    pool: &SqlitePool,
    actor: &SessionUser,
    request: AddLeaveRequest,
    correlation_id: &str,
) -> Result<LeaveDto, AppError> {
    let doctor = users::find_by_id(pool, &request.doctor_id)
        .await?
        .ok_or_else(|| {
            AppError::validation("Choose a valid doctor/staff member.")
                .field("doctorId", "Choose a valid doctor/staff member.")
        })?;
    let date = request.leave_date.trim().to_string();
    chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d").map_err(|_| {
        AppError::validation("Enter the leave date as YYYY-MM-DD.")
            .field("leaveDate", "Enter the leave date as YYYY-MM-DD.")
    })?;
    let reason = request.reason.trim().to_string();
    let now = to_storage_timestamp(SystemClock.now_utc());
    let id = new_id();
    let mut tx = pool.begin().await?;
    followups::insert_leave(&mut tx, &id, &doctor.id, &date, &reason, &actor.id, &now).await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "schedule.leave.add",
            target_type: Some("doctor_leave"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!("Added leave for {} on {}.", doctor.display_name, date),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(LeaveDto {
        id,
        doctor_id: doctor.id,
        doctor_name: doctor.display_name,
        leave_date: date,
        reason,
    })
}

pub async fn list_reminders(
    pool: &SqlitePool,
    status: Option<&str>,
) -> Result<Vec<ReminderDto>, AppError> {
    Ok(followups::list_reminders(pool, status, 200)
        .await?
        .into_iter()
        .map(|r| ReminderDto {
            id: r.id,
            source_type: r.source_type,
            patient_name: r.patient_name,
            patient_number: r.patient_number,
            doctor_name: r.doctor_name,
            due_at: r.due_at,
            status: r.status,
            message_hint: r.message_hint,
        })
        .collect())
}

pub async fn delete_closure(
    pool: &SqlitePool,
    actor: &SessionUser,
    closure_id: &str,
    correlation_id: &str,
) -> Result<(), AppError> {
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let rows = sqlx::query("DELETE FROM clinic_closures WHERE id = ?")
        .bind(closure_id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if rows == 0 {
        return Err(AppError::not_found("That closure no longer exists."));
    }
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "schedule.closure.delete",
            target_type: Some("clinic_closure"),
            target_id: Some(closure_id),
            outcome: "success",
            summary: "Deleted clinic closure.",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn delete_leave(
    pool: &SqlitePool,
    actor: &SessionUser,
    leave_id: &str,
    correlation_id: &str,
) -> Result<(), AppError> {
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let rows = sqlx::query("DELETE FROM doctor_leave WHERE id = ?")
        .bind(leave_id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if rows == 0 {
        return Err(AppError::not_found("That leave entry no longer exists."));
    }
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "schedule.leave.delete",
            target_type: Some("doctor_leave"),
            target_id: Some(leave_id),
            outcome: "success",
            summary: "Deleted doctor leave.",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn set_reminder_status(
    pool: &SqlitePool,
    actor: &SessionUser,
    reminder_id: &str,
    status: &str,
    correlation_id: &str,
) -> Result<ReminderDto, AppError> {
    let status = status.trim().to_lowercase();
    if !matches!(
        status.as_str(),
        "pending" | "prepared" | "cancelled" | "expired"
    ) {
        return Err(AppError::validation("Choose a valid reminder status.")
            .field("status", "Choose a valid reminder status."));
    }
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let rows = sqlx::query("UPDATE reminder_jobs SET status = ?, updated_at = ?, resolved_at = CASE WHEN ? IN ('prepared','cancelled','expired') THEN ? ELSE NULL END, resolved_by = CASE WHEN ? IN ('prepared','cancelled','expired') THEN ? ELSE NULL END WHERE id = ?")
        .bind(&status).bind(&now).bind(&status).bind(&now).bind(&status).bind(&actor.id).bind(reminder_id)
        .execute(&mut *tx).await?.rows_affected();
    if rows == 0 {
        return Err(AppError::not_found("That reminder no longer exists."));
    }
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "reminders.status",
            target_type: Some("reminder_job"),
            target_id: Some(reminder_id),
            outcome: "success",
            summary: &format!("Updated reminder status to {status}."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    let row = sqlx::query("SELECT r.id, r.source_type, r.source_id, r.patient_id, p.full_name AS patient_name, p.patient_number, u.display_name AS doctor_name, r.due_at, r.status, r.message_hint FROM reminder_jobs r JOIN patients p ON p.id=r.patient_id LEFT JOIN users u ON u.id=r.doctor_id WHERE r.id = ?")
        .bind(reminder_id).fetch_optional(pool).await?.ok_or_else(|| AppError::not_found("That reminder no longer exists."))?;
    use sqlx::Row;
    Ok(ReminderDto {
        id: row.try_get("id")?,
        source_type: row.try_get("source_type")?,
        patient_name: row.try_get("patient_name")?,
        patient_number: row.try_get("patient_number")?,
        doctor_name: row.try_get("doctor_name")?,
        due_at: row.try_get("due_at")?,
        status: row.try_get("status")?,
        message_hint: row.try_get("message_hint")?,
    })
}

//! Appointment and queue SQL.

use sqlx::{Row, SqliteConnection, SqlitePool};

#[derive(Debug, Clone)]
pub struct NewAppointment<'a> {
    pub patient_id: &'a str,
    pub doctor_id: &'a str,
    pub service_date: &'a str,
    pub start_time: &'a str,
    pub duration_minutes: i64,
    pub appointment_type: &'a str,
    pub reason: &'a str,
    pub status: &'a str,
    pub token_number: Option<i64>,
    pub fee_minor: Option<i64>,
    pub created_by: &'a str,
}

#[derive(Debug, Clone)]
pub struct AppointmentRow {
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

#[derive(Debug, Clone)]
pub struct StaffRow {
    pub id: String,
    pub display_name: String,
    pub role_name: String,
}

fn map_appointment(row: &sqlx::sqlite::SqliteRow) -> Result<AppointmentRow, sqlx::Error> {
    Ok(AppointmentRow {
        id: row.try_get("id")?,
        patient_id: row.try_get("patient_id")?,
        patient_number: row.try_get("patient_number")?,
        patient_name: row.try_get("patient_name")?,
        doctor_id: row.try_get("doctor_id")?,
        doctor_name: row.try_get("doctor_name")?,
        service_date: row.try_get("service_date")?,
        start_time: row.try_get("start_time")?,
        duration_minutes: row.try_get("duration_minutes")?,
        appointment_type: row.try_get("appointment_type")?,
        reason: row.try_get("reason")?,
        status: row.try_get("status")?,
        token_number: row.try_get("token_number")?,
        fee_minor: row.try_get("fee_minor")?,
        checked_in_at: row.try_get("checked_in_at")?,
        created_at: row.try_get("created_at")?,
    })
}

pub async fn insert(
    conn: &mut SqliteConnection,
    id: &str,
    entry: NewAppointment<'_>,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO appointments
            (id, patient_id, doctor_id, service_date, start_time, duration_minutes,
             appointment_type, reason, status, token_number, fee_minor,
             checked_in_at, created_at, updated_at, created_by, updated_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(entry.patient_id)
    .bind(entry.doctor_id)
    .bind(entry.service_date)
    .bind(entry.start_time)
    .bind(entry.duration_minutes)
    .bind(entry.appointment_type)
    .bind(entry.reason)
    .bind(entry.status)
    .bind(entry.token_number)
    .bind(entry.fee_minor)
    .bind(if entry.status == "waiting" {
        Some(now)
    } else {
        None
    })
    .bind(now)
    .bind(now)
    .bind(entry.created_by)
    .bind(entry.created_by)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Allocate the next queue token for one doctor on one business date.
pub async fn next_token(
    conn: &mut SqliteConnection,
    doctor_id: &str,
    service_date: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO token_sequences (doctor_id, service_date, next_value)
         VALUES (?, ?, 1)
         ON CONFLICT(doctor_id, service_date) DO NOTHING",
    )
    .bind(doctor_id)
    .bind(service_date)
    .execute(&mut *conn)
    .await?;

    let value: i64 = sqlx::query_scalar(
        "SELECT next_value FROM token_sequences WHERE doctor_id = ? AND service_date = ?",
    )
    .bind(doctor_id)
    .bind(service_date)
    .fetch_one(&mut *conn)
    .await?;

    sqlx::query(
        "UPDATE token_sequences SET next_value = next_value + 1
         WHERE doctor_id = ? AND service_date = ?",
    )
    .bind(doctor_id)
    .bind(service_date)
    .execute(&mut *conn)
    .await?;

    Ok(value)
}

pub async fn find_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<AppointmentRow>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT a.id, a.patient_id, p.patient_number,
                p.full_name AS patient_name, a.doctor_id, u.display_name AS doctor_name,
                a.service_date, a.start_time, a.duration_minutes, a.appointment_type,
                a.reason, a.status, a.token_number, a.fee_minor, a.checked_in_at, a.created_at
         FROM appointments a
         JOIN patients p ON p.id = a.patient_id
         JOIN users u ON u.id = a.doctor_id
         WHERE a.id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(map_appointment).transpose()
}

pub async fn list_by_date(
    pool: &SqlitePool,
    service_date: &str,
) -> Result<Vec<AppointmentRow>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT a.id, a.patient_id, p.patient_number,
                p.full_name AS patient_name, a.doctor_id, u.display_name AS doctor_name,
                a.service_date, a.start_time, a.duration_minutes, a.appointment_type,
                a.reason, a.status, a.token_number, a.fee_minor, a.checked_in_at, a.created_at
         FROM appointments a
         JOIN patients p ON p.id = a.patient_id
         JOIN users u ON u.id = a.doctor_id
         WHERE a.service_date = ?
         ORDER BY a.start_time, a.token_number, a.created_at",
    )
    .bind(service_date)
    .fetch_all(pool)
    .await?;
    rows.iter().map(map_appointment).collect()
}

pub async fn list_queue(
    pool: &SqlitePool,
    service_date: &str,
) -> Result<Vec<AppointmentRow>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT a.id, a.patient_id, p.patient_number,
                p.full_name AS patient_name, a.doctor_id, u.display_name AS doctor_name,
                a.service_date, a.start_time, a.duration_minutes, a.appointment_type,
                a.reason, a.status, a.token_number, a.fee_minor, a.checked_in_at, a.created_at
         FROM appointments a
         JOIN patients p ON p.id = a.patient_id
         JOIN users u ON u.id = a.doctor_id
         WHERE a.service_date = ? AND a.token_number IS NOT NULL
           AND a.status IN ('waiting', 'called', 'in_consultation', 'completed', 'skipped')
         ORDER BY CASE a.status
                    WHEN 'waiting' THEN 0
                    WHEN 'called' THEN 1
                    WHEN 'in_consultation' THEN 2
                    WHEN 'completed' THEN 3
                    WHEN 'skipped' THEN 4
                    ELSE 5 END,
                  a.token_number, a.created_at",
    )
    .bind(service_date)
    .fetch_all(pool)
    .await?;
    rows.iter().map(map_appointment).collect()
}

pub async fn has_active_for_patient(
    pool: &SqlitePool,
    patient_id: &str,
    doctor_id: &str,
    service_date: &str,
    exclude_id: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM appointments
         WHERE patient_id = ? AND doctor_id = ? AND service_date = ?
           AND status IN ('booked', 'waiting', 'called', 'in_consultation')
           AND (? IS NULL OR id <> ?)",
    )
    .bind(patient_id)
    .bind(doctor_id)
    .bind(service_date)
    .bind(exclude_id)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(count > 0)
}

pub async fn list_between(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<Vec<AppointmentRow>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT a.id, a.patient_id, p.patient_number,
                p.full_name AS patient_name, a.doctor_id, u.display_name AS doctor_name,
                a.service_date, a.start_time, a.duration_minutes, a.appointment_type,
                a.reason, a.status, a.token_number, a.fee_minor, a.checked_in_at, a.created_at
         FROM appointments a
         JOIN patients p ON p.id = a.patient_id
         JOIN users u ON u.id = a.doctor_id
         WHERE a.service_date BETWEEN ? AND ?
         ORDER BY a.service_date, a.start_time, a.created_at",
    )
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await?;
    rows.iter().map(map_appointment).collect()
}

pub async fn set_status(
    conn: &mut SqliteConnection,
    id: &str,
    status: &str,
    reason: Option<&str>,
    actor_id: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE appointments SET
            status = ?,
            updated_at = ?,
            updated_by = ?,
            checked_in_at = CASE WHEN ? = 'waiting' THEN COALESCE(checked_in_at, ?) ELSE checked_in_at END,
            called_at = CASE WHEN ? = 'called' THEN ? WHEN ? = 'waiting' THEN NULL ELSE called_at END,
            started_at = CASE WHEN ? = 'in_consultation' THEN ? WHEN ? IN ('waiting', 'called') THEN NULL ELSE started_at END,
            completed_at = CASE WHEN ? = 'completed' THEN ? ELSE completed_at END,
            cancelled_reason = CASE WHEN ? IN ('cancelled', 'no_show') THEN ? ELSE cancelled_reason END
         WHERE id = ?",
    )
    .bind(status)
    .bind(now)
    .bind(actor_id)
    .bind(status)
    .bind(now)
    .bind(status)
    .bind(now)
    .bind(status)
    .bind(status)
    .bind(now)
    .bind(status)
    .bind(status)
    .bind(now)
    .bind(status)
    .bind(reason)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

pub async fn check_in(
    conn: &mut SqliteConnection,
    id: &str,
    token_number: i64,
    actor_id: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE appointments SET
            status = 'waiting',
            token_number = ?,
            checked_in_at = COALESCE(checked_in_at, ?),
            called_at = NULL,
            started_at = NULL,
            completed_at = NULL,
            updated_at = ?,
            updated_by = ?
         WHERE id = ?",
    )
    .bind(token_number)
    .bind(now)
    .bind(now)
    .bind(actor_id)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

pub async fn reschedule(
    conn: &mut SqliteConnection,
    id: &str,
    service_date: &str,
    start_time: &str,
    duration_minutes: i64,
    actor_id: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE appointments SET
            service_date = ?, start_time = ?, duration_minutes = ?,
            status = 'booked', token_number = NULL, checked_in_at = NULL,
            called_at = NULL, started_at = NULL, completed_at = NULL,
            cancelled_reason = NULL, updated_at = ?, updated_by = ?
         WHERE id = ?",
    )
    .bind(service_date)
    .bind(start_time)
    .bind(duration_minutes)
    .bind(now)
    .bind(actor_id)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_event(
    conn: &mut SqliteConnection,
    id: &str,
    appointment_id: &str,
    event_type: &str,
    from_status: Option<&str>,
    to_status: Option<&str>,
    note: &str,
    actor_id: &str,
    actor_name: &str,
    occurred_at: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO appointment_events
            (id, appointment_id, event_type, from_status, to_status, note,
             occurred_at, actor_user_id, actor_name)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(appointment_id)
    .bind(event_type)
    .bind(from_status)
    .bind(to_status)
    .bind(note)
    .bind(occurred_at)
    .bind(actor_id)
    .bind(actor_name)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn list_staff(pool: &SqlitePool) -> Result<Vec<StaffRow>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT u.id, u.display_name, r.name AS role_name
         FROM users u JOIN roles r ON r.id = u.role_id
         WHERE u.is_active = 1
         ORDER BY CASE WHEN r.key = 'doctor' THEN 0 ELSE 1 END,
                  u.display_name COLLATE NOCASE",
    )
    .fetch_all(pool)
    .await?;

    rows.iter()
        .map(|row| {
            Ok(StaffRow {
                id: row.try_get("id")?,
                display_name: row.try_get("display_name")?,
                role_name: row.try_get("role_name")?,
            })
        })
        .collect()
}

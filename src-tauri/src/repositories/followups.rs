//! Follow-up, closure, leave, and reminder-job SQL.

use sqlx::{Row, SqliteConnection, SqlitePool};

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct FollowUpRow {
    pub id: String,
    pub patient_id: String,
    pub patient_number: String,
    pub patient_name: String,
    pub doctor_id: Option<String>,
    pub doctor_name: Option<String>,
    pub source_appointment_id: Option<String>,
    pub due_date: String,
    pub reason: String,
    pub priority: String,
    pub status: String,
    pub notes: String,
    pub scheduled_appointment_id: Option<String>,
    pub completed_appointment_id: Option<String>,
    pub created_at: String,
}

fn map(row: &sqlx::sqlite::SqliteRow) -> Result<FollowUpRow, sqlx::Error> {
    Ok(FollowUpRow {
        id: row.try_get("id")?,
        patient_id: row.try_get("patient_id")?,
        patient_number: row.try_get("patient_number")?,
        patient_name: row.try_get("patient_name")?,
        doctor_id: row.try_get("doctor_id")?,
        doctor_name: row.try_get("doctor_name")?,
        source_appointment_id: row.try_get("source_appointment_id")?,
        due_date: row.try_get("due_date")?,
        reason: row.try_get("reason")?,
        priority: row.try_get("priority")?,
        status: row.try_get("status")?,
        notes: row.try_get("notes")?,
        scheduled_appointment_id: row.try_get("scheduled_appointment_id")?,
        completed_appointment_id: row.try_get("completed_appointment_id")?,
        created_at: row.try_get("created_at")?,
    })
}

pub async fn list(
    pool: &SqlitePool,
    status: Option<&str>,
    limit: i64,
) -> Result<Vec<FollowUpRow>, sqlx::Error> {
    let rows = match status {
        Some(s) if !s.trim().is_empty() => {
            sqlx::query("SELECT f.id, f.patient_id, p.patient_number, p.full_name AS patient_name,
       f.doctor_id, u.display_name AS doctor_name, f.source_appointment_id, f.due_date, f.reason,
       f.priority, f.status, f.notes, f.scheduled_appointment_id, f.completed_appointment_id, f.created_at
FROM follow_ups f
JOIN patients p ON p.id = f.patient_id
LEFT JOIN users u ON u.id = f.doctor_id
WHERE f.status = ? ORDER BY f.due_date ASC, f.created_at ASC LIMIT ?")
                .bind(s).bind(limit).fetch_all(pool).await?
        }
        _ => {
            sqlx::query("SELECT f.id, f.patient_id, p.patient_number, p.full_name AS patient_name,
       f.doctor_id, u.display_name AS doctor_name, f.source_appointment_id, f.due_date, f.reason,
       f.priority, f.status, f.notes, f.scheduled_appointment_id, f.completed_appointment_id, f.created_at
FROM follow_ups f
JOIN patients p ON p.id = f.patient_id
LEFT JOIN users u ON u.id = f.doctor_id
ORDER BY CASE f.status WHEN 'due' THEN 0 WHEN 'missed' THEN 1 WHEN 'scheduled' THEN 2 ELSE 3 END, f.due_date ASC LIMIT ?")
                .bind(limit).fetch_all(pool).await?
        }
    };
    rows.iter().map(map).collect()
}

pub async fn find_by_id(pool: &SqlitePool, id: &str) -> Result<Option<FollowUpRow>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT f.id, f.patient_id, p.patient_number, p.full_name AS patient_name,
       f.doctor_id, u.display_name AS doctor_name, f.source_appointment_id, f.due_date, f.reason,
       f.priority, f.status, f.notes, f.scheduled_appointment_id, f.completed_appointment_id, f.created_at
FROM follow_ups f
JOIN patients p ON p.id = f.patient_id
LEFT JOIN users u ON u.id = f.doctor_id
WHERE f.id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(map).transpose()
}

#[allow(clippy::too_many_arguments)]
pub async fn insert(
    conn: &mut SqliteConnection,
    id: &str,
    patient_id: &str,
    doctor_id: Option<&str>,
    source_appointment_id: Option<&str>,
    due_date: &str,
    reason: &str,
    priority: &str,
    notes: &str,
    actor_id: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO follow_ups (id, patient_id, doctor_id, source_appointment_id, due_date, reason, priority, status, notes, created_at, updated_at, created_by, updated_by)
                 VALUES (?, ?, ?, ?, ?, ?, ?, 'due', ?, ?, ?, ?, ?)")
        .bind(id).bind(patient_id).bind(doctor_id).bind(source_appointment_id).bind(due_date).bind(reason).bind(priority).bind(notes).bind(now).bind(now).bind(actor_id).bind(actor_id)
        .execute(&mut *conn).await?;
    Ok(())
}

pub async fn set_status(
    conn: &mut SqliteConnection,
    id: &str,
    status: &str,
    scheduled_appointment_id: Option<&str>,
    completed_appointment_id: Option<&str>,
    actor_id: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("UPDATE follow_ups SET status = ?, scheduled_appointment_id = COALESCE(?, scheduled_appointment_id), completed_appointment_id = COALESCE(?, completed_appointment_id), updated_at = ?, updated_by = ? WHERE id = ?")
        .bind(status).bind(scheduled_appointment_id).bind(completed_appointment_id).bind(now).bind(actor_id).bind(id)
        .execute(&mut *conn).await?;
    Ok(result.rows_affected())
}

#[derive(Debug, Clone)]
pub struct ClosureRow {
    pub id: String,
    pub closure_date: String,
    pub reason: String,
}
pub async fn list_closures(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<Vec<ClosureRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT id, closure_date, reason FROM clinic_closures WHERE closure_date BETWEEN ? AND ? ORDER BY closure_date ASC")
        .bind(from).bind(to).fetch_all(pool).await?;
    rows.into_iter()
        .map(|r| {
            Ok(ClosureRow {
                id: r.try_get("id")?,
                closure_date: r.try_get("closure_date")?,
                reason: r.try_get("reason")?,
            })
        })
        .collect()
}
pub async fn closure_exists(pool: &SqlitePool, date: &str) -> Result<bool, sqlx::Error> {
    let v: Option<String> =
        sqlx::query_scalar("SELECT id FROM clinic_closures WHERE closure_date = ?")
            .bind(date)
            .fetch_optional(pool)
            .await?;
    Ok(v.is_some())
}
pub async fn insert_closure(
    conn: &mut SqliteConnection,
    id: &str,
    date: &str,
    reason: &str,
    actor_id: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT OR IGNORE INTO clinic_closures (id, closure_date, reason, created_at, created_by) VALUES (?, ?, ?, ?, ?)")
        .bind(id).bind(date).bind(reason).bind(now).bind(actor_id).execute(&mut *conn).await?;
    Ok(())
}

#[derive(Debug, Clone)]
pub struct LeaveRow {
    pub id: String,
    pub doctor_id: String,
    pub doctor_name: String,
    pub leave_date: String,
    pub reason: String,
}
pub async fn list_leave(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<Vec<LeaveRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT l.id, l.doctor_id, u.display_name AS doctor_name, l.leave_date, l.reason FROM doctor_leave l JOIN users u ON u.id=l.doctor_id WHERE l.leave_date BETWEEN ? AND ? ORDER BY l.leave_date ASC, u.display_name ASC")
        .bind(from).bind(to).fetch_all(pool).await?;
    rows.into_iter()
        .map(|r| {
            Ok(LeaveRow {
                id: r.try_get("id")?,
                doctor_id: r.try_get("doctor_id")?,
                doctor_name: r.try_get("doctor_name")?,
                leave_date: r.try_get("leave_date")?,
                reason: r.try_get("reason")?,
            })
        })
        .collect()
}
pub async fn leave_exists(
    pool: &SqlitePool,
    doctor_id: &str,
    date: &str,
) -> Result<bool, sqlx::Error> {
    let v: Option<String> =
        sqlx::query_scalar("SELECT id FROM doctor_leave WHERE doctor_id = ? AND leave_date = ?")
            .bind(doctor_id)
            .bind(date)
            .fetch_optional(pool)
            .await?;
    Ok(v.is_some())
}
pub async fn insert_leave(
    conn: &mut SqliteConnection,
    id: &str,
    doctor_id: &str,
    date: &str,
    reason: &str,
    actor_id: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT OR IGNORE INTO doctor_leave (id, doctor_id, leave_date, reason, created_at, created_by) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(id).bind(doctor_id).bind(date).bind(reason).bind(now).bind(actor_id).execute(&mut *conn).await?;
    Ok(())
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ReminderRow {
    pub id: String,
    pub source_type: String,
    pub source_id: String,
    pub patient_id: String,
    pub patient_name: String,
    pub patient_number: String,
    pub doctor_name: Option<String>,
    pub due_at: String,
    pub status: String,
    pub message_hint: String,
}
pub async fn list_reminders(
    pool: &SqlitePool,
    status: Option<&str>,
    limit: i64,
) -> Result<Vec<ReminderRow>, sqlx::Error> {
    let rows = match status {
        Some(s) if !s.trim().is_empty() => sqlx::query(
            "SELECT r.id, r.source_type, r.source_id, r.patient_id, p.full_name AS patient_name, p.patient_number, u.display_name AS doctor_name, r.due_at, r.status, r.message_hint
        FROM reminder_jobs r JOIN patients p ON p.id=r.patient_id LEFT JOIN users u ON u.id=r.doctor_id
        WHERE r.status=? ORDER BY r.due_at ASC LIMIT ?"
        ).bind(s).bind(limit).fetch_all(pool).await?,
        _ => sqlx::query(
            "SELECT r.id, r.source_type, r.source_id, r.patient_id, p.full_name AS patient_name, p.patient_number, u.display_name AS doctor_name, r.due_at, r.status, r.message_hint
        FROM reminder_jobs r JOIN patients p ON p.id=r.patient_id LEFT JOIN users u ON u.id=r.doctor_id
        ORDER BY CASE r.status WHEN 'pending' THEN 0 WHEN 'prepared' THEN 1 ELSE 2 END, r.due_at ASC LIMIT ?"
        ).bind(limit).fetch_all(pool).await?,
    };
    rows.into_iter()
        .map(|r| {
            Ok(ReminderRow {
                id: r.try_get("id")?,
                source_type: r.try_get("source_type")?,
                source_id: r.try_get("source_id")?,
                patient_id: r.try_get("patient_id")?,
                patient_name: r.try_get("patient_name")?,
                patient_number: r.try_get("patient_number")?,
                doctor_name: r.try_get("doctor_name")?,
                due_at: r.try_get("due_at")?,
                status: r.try_get("status")?,
                message_hint: r.try_get("message_hint")?,
            })
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_reminder(
    conn: &mut SqliteConnection,
    id: &str,
    source_type: &str,
    source_id: &str,
    patient_id: &str,
    doctor_id: Option<&str>,
    due_at: &str,
    message_hint: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT OR IGNORE INTO reminder_jobs (id, source_type, source_id, patient_id, doctor_id, due_at, channel, status, message_hint, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, 'whatsapp_manual', 'pending', ?, ?, ?)")
        .bind(id).bind(source_type).bind(source_id).bind(patient_id).bind(doctor_id).bind(due_at).bind(message_hint).bind(now).bind(now)
        .execute(&mut *conn).await?;
    Ok(())
}
pub async fn cancel_reminders_for_source(
    conn: &mut SqliteConnection,
    source_type: &str,
    source_id: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE reminder_jobs SET status='cancelled', updated_at=? WHERE source_type=? AND source_id=? AND status='pending'")
        .bind(now).bind(source_type).bind(source_id).execute(&mut *conn).await?;
    Ok(r.rows_affected())
}

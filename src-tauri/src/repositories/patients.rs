//! Patient registry SQL.

use sqlx::{QueryBuilder, Row, Sqlite, SqliteConnection, SqlitePool};

#[derive(Debug, Clone)]
pub struct NewPatient<'a> {
    pub patient_number: &'a str,
    pub full_name: &'a str,
    pub phone: Option<&'a str>,
    pub gender: &'a str,
    pub date_of_birth: Option<&'a str>,
    pub guardian_name: Option<&'a str>,
    pub address: Option<&'a str>,
    pub notes: &'a str,
    pub created_by: &'a str,
}

#[derive(Debug, Clone)]
pub struct PatientRow {
    pub id: String,
    pub patient_number: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub gender: String,
    pub date_of_birth: Option<String>,
    pub guardian_name: Option<String>,
    pub address: Option<String>,
    pub notes: String,
    pub is_archived: bool,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct PatientListRow {
    pub patient: PatientRow,
    pub last_visit_date: Option<String>,
    pub next_appointment_date: Option<String>,
    pub alert_count: i64,
}

#[derive(Debug, Clone)]
pub struct AlertRow {
    pub id: String,
    pub kind: String,
    pub text: String,
    pub created_at: String,
}

fn map_patient(row: &sqlx::sqlite::SqliteRow) -> Result<PatientRow, sqlx::Error> {
    Ok(PatientRow {
        id: row.try_get("id")?,
        patient_number: row.try_get("patient_number")?,
        full_name: row.try_get("full_name")?,
        phone: row.try_get("phone")?,
        gender: row.try_get("gender")?,
        date_of_birth: row.try_get("date_of_birth")?,
        guardian_name: row.try_get("guardian_name")?,
        address: row.try_get("address")?,
        notes: row.try_get("notes")?,
        is_archived: row.try_get::<i64, _>("is_archived")? != 0,
        created_at: row.try_get("created_at")?,
    })
}

/// Allocate the next patient number inside the caller's transaction. SQLite
/// serializes writers, so the read/update pair cannot hand out a duplicate.
pub async fn next_patient_number(conn: &mut SqliteConnection) -> Result<String, sqlx::Error> {
    let row = sqlx::query("SELECT prefix, next_value FROM number_sequences WHERE key = 'patients'")
        .fetch_one(&mut *conn)
        .await?;
    let prefix: String = row.try_get("prefix")?;
    let next_value: i64 = row.try_get("next_value")?;

    sqlx::query("UPDATE number_sequences SET next_value = next_value + 1 WHERE key = 'patients'")
        .execute(&mut *conn)
        .await?;

    Ok(format!("{prefix}{next_value}"))
}

pub async fn insert(
    conn: &mut SqliteConnection,
    id: &str,
    entry: NewPatient<'_>,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO patients
            (id, patient_number, full_name, phone, gender, date_of_birth,
             guardian_name, address, notes, is_archived, created_at, updated_at,
             created_by, updated_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 0, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(entry.patient_number)
    .bind(entry.full_name)
    .bind(entry.phone)
    .bind(entry.gender)
    .bind(entry.date_of_birth)
    .bind(entry.guardian_name)
    .bind(entry.address)
    .bind(entry.notes)
    .bind(now)
    .bind(now)
    .bind(entry.created_by)
    .bind(entry.created_by)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn list(
    pool: &SqlitePool,
    search: Option<&str>,
    include_archived: bool,
    today: &str,
    limit: i64,
) -> Result<Vec<PatientListRow>, sqlx::Error> {
    let mut builder = QueryBuilder::<Sqlite>::new(
        "SELECT p.id, p.patient_number, p.full_name, p.phone, p.gender,
                p.date_of_birth, p.guardian_name, p.address, p.notes,
                p.is_archived, p.created_at, p.updated_at,
                (SELECT MAX(a.service_date) FROM appointments a
                    WHERE a.patient_id = p.id AND a.status = 'completed')
                    AS last_visit_date,
                (SELECT MIN(a.service_date) FROM appointments a
                    WHERE a.patient_id = p.id AND a.service_date >= ",
    );
    builder.push_bind(today);
    builder.push(
        " AND a.status IN ('booked', 'waiting', 'called', 'in_consultation'))
                    AS next_appointment_date,
                (SELECT COUNT(*) FROM patient_alerts al
                    WHERE al.patient_id = p.id) AS alert_count
         FROM patients p WHERE 1 = 1",
    );

    if !include_archived {
        builder.push(" AND p.is_archived = 0");
    }

    if let Some(search) = search.filter(|value| !value.trim().is_empty()) {
        let pattern = format!("%{}%", search.trim());
        builder.push(" AND (p.patient_number LIKE ");
        builder.push_bind(pattern.clone());
        builder.push(" OR p.full_name LIKE ");
        builder.push_bind(pattern.clone());
        builder.push(" OR COALESCE(p.phone, '') LIKE ");
        builder.push_bind(pattern);
        builder.push(")");
    }

    builder
        .push(" ORDER BY p.full_name COLLATE NOCASE, p.patient_number LIMIT ")
        .push_bind(limit.clamp(1, 500));

    let rows = builder.build().fetch_all(pool).await?;
    rows.iter()
        .map(|row| {
            Ok(PatientListRow {
                patient: map_patient(row)?,
                last_visit_date: row.try_get("last_visit_date")?,
                next_appointment_date: row.try_get("next_appointment_date")?,
                alert_count: row.try_get("alert_count")?,
            })
        })
        .collect()
}

pub async fn find_by_id(pool: &SqlitePool, id: &str) -> Result<Option<PatientRow>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT id, patient_number, full_name, phone, gender, date_of_birth,
                guardian_name, address, notes, is_archived, created_at, updated_at
         FROM patients WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(map_patient).transpose()
}

pub async fn set_archived(
    conn: &mut SqliteConnection,
    id: &str,
    archived: bool,
    actor_id: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE patients
         SET is_archived = ?, updated_at = ?, updated_by = ?
         WHERE id = ?",
    )
    .bind(if archived { 1 } else { 0 })
    .bind(now)
    .bind(actor_id)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

pub async fn update(
    conn: &mut SqliteConnection,
    id: &str,
    patient: &NewPatient<'_>,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE patients
         SET full_name = ?, phone = ?, gender = ?, date_of_birth = ?, guardian_name = ?,
             address = ?, notes = ?, updated_at = ?, updated_by = ?
         WHERE id = ?",
    )
    .bind(patient.full_name)
    .bind(patient.phone)
    .bind(patient.gender)
    .bind(patient.date_of_birth)
    .bind(patient.guardian_name)
    .bind(patient.address)
    .bind(patient.notes)
    .bind(now)
    .bind(patient.created_by)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

pub async fn insert_alert(
    conn: &mut SqliteConnection,
    id: &str,
    patient_id: &str,
    kind: &str,
    text: &str,
    created_by: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO patient_alerts (id, patient_id, kind, text, created_at, created_by)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(patient_id)
    .bind(kind)
    .bind(text)
    .bind(now)
    .bind(created_by)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn list_alerts(
    pool: &SqlitePool,
    patient_id: &str,
) -> Result<Vec<AlertRow>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, kind, text, created_at
         FROM patient_alerts WHERE patient_id = ?
         ORDER BY created_at DESC, id DESC",
    )
    .bind(patient_id)
    .fetch_all(pool)
    .await?;

    rows.iter()
        .map(|row| {
            Ok(AlertRow {
                id: row.try_get("id")?,
                kind: row.try_get("kind")?,
                text: row.try_get("text")?,
                created_at: row.try_get("created_at")?,
            })
        })
        .collect()
}

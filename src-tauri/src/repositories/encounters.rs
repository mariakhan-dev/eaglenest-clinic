use sqlx::{Row, SqliteConnection, SqlitePool};

#[derive(Debug, Clone)]
pub struct EncounterRow {
    pub id: String,
    pub patient_id: String,
    pub patient_number: String,
    pub patient_name: String,
    pub appointment_id: Option<String>,
    pub doctor_id: Option<String>,
    pub doctor_name: Option<String>,
    pub status: String,
    pub revision: i64,
    pub chief_complaint: String,
    pub history: String,
    pub examination: String,
    pub assessment: String,
    pub diagnosis: String,
    pub plan: String,
    pub advice: String,
    pub notes: String,
    pub vitals_json: String,
    pub follow_up_date: Option<String>,
    pub follow_up_reason: String,
    pub finalized_at: Option<String>,
    pub finalized_by: Option<String>,
    pub current_snapshot_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

fn map(row: &sqlx::sqlite::SqliteRow) -> Result<EncounterRow, sqlx::Error> {
    Ok(EncounterRow {
        id: row.try_get("id")?,
        patient_id: row.try_get("patient_id")?,
        patient_number: row.try_get("patient_number")?,
        patient_name: row.try_get("patient_name")?,
        appointment_id: row.try_get("appointment_id")?,
        doctor_id: row.try_get("doctor_id")?,
        doctor_name: row.try_get("doctor_name")?,
        status: row.try_get("status")?,
        revision: row.try_get("revision")?,
        chief_complaint: row.try_get("chief_complaint")?,
        history: row.try_get("history")?,
        examination: row.try_get("examination")?,
        assessment: row.try_get("assessment")?,
        diagnosis: row.try_get("diagnosis")?,
        plan: row.try_get("plan")?,
        advice: row.try_get("advice")?,
        notes: row.try_get("notes")?,
        vitals_json: row.try_get("vitals_json")?,
        follow_up_date: row.try_get("follow_up_date")?,
        follow_up_reason: row.try_get("follow_up_reason")?,
        finalized_at: row.try_get("finalized_at")?,
        finalized_by: row.try_get("finalized_by")?,
        current_snapshot_id: row.try_get("current_snapshot_id")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}

pub async fn list(
    pool: &SqlitePool,
    patient_id: Option<&str>,
    limit: i64,
) -> Result<Vec<EncounterRow>, sqlx::Error> {
    let rows = match patient_id.filter(|v| !v.trim().is_empty()) {
        Some(pid) => sqlx::query(
            "SELECT e.id, e.patient_id, p.patient_number, p.full_name AS patient_name, e.appointment_id, e.doctor_id, u.display_name AS doctor_name, e.status, e.revision, e.chief_complaint, e.history, e.examination, e.assessment, e.diagnosis, e.plan, e.advice, e.notes, e.vitals_json, e.follow_up_date, e.follow_up_reason, e.finalized_at, e.finalized_by, e.current_snapshot_id, e.created_at, e.updated_at FROM encounters e JOIN patients p ON p.id = e.patient_id LEFT JOIN users u ON u.id = e.doctor_id WHERE e.patient_id = ? ORDER BY e.updated_at DESC LIMIT ?"
        ).bind(pid).bind(limit).fetch_all(pool).await?,
        None => sqlx::query(
            "SELECT e.id, e.patient_id, p.patient_number, p.full_name AS patient_name, e.appointment_id, e.doctor_id, u.display_name AS doctor_name, e.status, e.revision, e.chief_complaint, e.history, e.examination, e.assessment, e.diagnosis, e.plan, e.advice, e.notes, e.vitals_json, e.follow_up_date, e.follow_up_reason, e.finalized_at, e.finalized_by, e.current_snapshot_id, e.created_at, e.updated_at FROM encounters e JOIN patients p ON p.id = e.patient_id LEFT JOIN users u ON u.id = e.doctor_id ORDER BY e.updated_at DESC LIMIT ?"
        ).bind(limit).fetch_all(pool).await?,
    };
    rows.iter().map(map).collect()
}

pub async fn find_by_id(pool: &SqlitePool, id: &str) -> Result<Option<EncounterRow>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT e.id, e.patient_id, p.patient_number, p.full_name AS patient_name, e.appointment_id, e.doctor_id, u.display_name AS doctor_name, e.status, e.revision, e.chief_complaint, e.history, e.examination, e.assessment, e.diagnosis, e.plan, e.advice, e.notes, e.vitals_json, e.follow_up_date, e.follow_up_reason, e.finalized_at, e.finalized_by, e.current_snapshot_id, e.created_at, e.updated_at FROM encounters e JOIN patients p ON p.id = e.patient_id LEFT JOIN users u ON u.id = e.doctor_id WHERE e.id = ?"
    ).bind(id).fetch_optional(pool).await?;
    row.as_ref().map(map).transpose()
}

#[derive(Debug, Clone)]
pub struct NewEncounter<'a> {
    pub patient_id: &'a str,
    pub appointment_id: Option<&'a str>,
    pub doctor_id: Option<&'a str>,
    pub chief_complaint: &'a str,
    pub history: &'a str,
    pub examination: &'a str,
    pub assessment: &'a str,
    pub diagnosis: &'a str,
    pub plan: &'a str,
    pub advice: &'a str,
    pub notes: &'a str,
    pub vitals_json: &'a str,
    pub follow_up_date: Option<&'a str>,
    pub follow_up_reason: &'a str,
    pub created_by: &'a str,
}

pub async fn insert(
    conn: &mut SqliteConnection,
    id: &str,
    e: &NewEncounter<'_>,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO encounters (id, patient_id, appointment_id, doctor_id, status, revision, chief_complaint, history, examination, assessment, diagnosis, plan, advice, notes, vitals_json, follow_up_date, follow_up_reason, created_at, updated_at, created_by, updated_by) VALUES (?, ?, ?, ?, 'draft', 1, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")
      .bind(id).bind(e.patient_id).bind(e.appointment_id).bind(e.doctor_id)
      .bind(e.chief_complaint).bind(e.history).bind(e.examination).bind(e.assessment).bind(e.diagnosis)
      .bind(e.plan).bind(e.advice).bind(e.notes).bind(e.vitals_json)
      .bind(e.follow_up_date).bind(e.follow_up_reason)
      .bind(now).bind(now).bind(e.created_by).bind(e.created_by)
      .execute(&mut *conn).await?;
    Ok(())
}

#[derive(Debug, Clone)]
pub struct EncounterUpdate<'a> {
    pub chief_complaint: &'a str,
    pub history: &'a str,
    pub examination: &'a str,
    pub assessment: &'a str,
    pub diagnosis: &'a str,
    pub plan: &'a str,
    pub advice: &'a str,
    pub notes: &'a str,
    pub vitals_json: &'a str,
    pub follow_up_date: Option<&'a str>,
    pub follow_up_reason: &'a str,
    pub updated_by: &'a str,
}

pub async fn update_draft(
    conn: &mut SqliteConnection,
    id: &str,
    expected_revision: i64,
    u: &EncounterUpdate<'_>,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE encounters SET revision = revision + 1, chief_complaint=?, history=?, examination=?, assessment=?, diagnosis=?, plan=?, advice=?, notes=?, vitals_json=?, follow_up_date=?, follow_up_reason=?, updated_at=?, updated_by=? WHERE id=? AND status='draft' AND revision=?")
      .bind(u.chief_complaint).bind(u.history).bind(u.examination).bind(u.assessment).bind(u.diagnosis)
      .bind(u.plan).bind(u.advice).bind(u.notes).bind(u.vitals_json)
      .bind(u.follow_up_date).bind(u.follow_up_reason).bind(now).bind(u.updated_by)
      .bind(id).bind(expected_revision)
      .execute(&mut *conn).await?;
    Ok(r.rows_affected())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_revision(
    conn: &mut SqliteConnection,
    id: &str,
    encounter_id: &str,
    revision: i64,
    source: &str,
    payload_json: &str,
    actor_id: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO encounter_revisions (id, encounter_id, revision, saved_at, saved_by, source, payload_json) VALUES (?, ?, ?, ?, ?, ?, ?)")
      .bind(id).bind(encounter_id).bind(revision).bind(now).bind(actor_id).bind(source).bind(payload_json)
      .execute(&mut *conn).await?;
    Ok(())
}

pub async fn finalize(
    conn: &mut SqliteConnection,
    id: &str,
    expected_revision: i64,
    snapshot_id: &str,
    actor_id: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE encounters SET status='finalized', finalized_at=?, finalized_by=?, current_snapshot_id=?, updated_at=?, updated_by=? WHERE id=? AND status='draft' AND revision=?")
      .bind(now).bind(actor_id).bind(snapshot_id).bind(now).bind(actor_id).bind(id).bind(expected_revision)
      .execute(&mut *conn).await?;
    Ok(r.rows_affected())
}

pub async fn mark_amended(
    conn: &mut SqliteConnection,
    id: &str,
    snapshot_id: &str,
    actor_id: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE encounters SET status='amended', current_snapshot_id=?, updated_at=?, updated_by=? WHERE id=? AND status IN ('finalized','amended')")
      .bind(snapshot_id).bind(now).bind(actor_id).bind(id)
      .execute(&mut *conn).await?;
    Ok(r.rows_affected())
}

#[derive(Debug, Clone)]
pub struct SnapshotRow {
    pub id: String,
    pub encounter_id: String,
    pub version: i64,
    pub kind: String,
    pub reason: String,
    pub snapshot_json: String,
    pub created_at: String,
    pub author_name: String,
}

pub async fn next_snapshot_version(
    conn: &mut SqliteConnection,
    encounter_id: &str,
) -> Result<i64, sqlx::Error> {
    let v: Option<i64> =
        sqlx::query_scalar("SELECT MAX(version) FROM encounter_snapshots WHERE encounter_id = ?")
            .bind(encounter_id)
            .fetch_one(&mut *conn)
            .await?;
    Ok(v.unwrap_or(0) + 1)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_snapshot(
    conn: &mut SqliteConnection,
    id: &str,
    encounter_id: &str,
    version: i64,
    kind: &str,
    reason: &str,
    snapshot_json: &str,
    actor_id: &str,
    author_name: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO encounter_snapshots (id, encounter_id, version, kind, reason, snapshot_json, created_at, created_by, author_name) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
      .bind(id).bind(encounter_id).bind(version).bind(kind).bind(reason).bind(snapshot_json).bind(now).bind(actor_id).bind(author_name)
      .execute(&mut *conn).await?;
    Ok(())
}

pub async fn list_snapshots(
    pool: &SqlitePool,
    encounter_id: &str,
) -> Result<Vec<SnapshotRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT id, encounter_id, version, kind, reason, snapshot_json, created_at, author_name FROM encounter_snapshots WHERE encounter_id=? ORDER BY version DESC")
      .bind(encounter_id).fetch_all(pool).await?;
    rows.into_iter()
        .map(|r| {
            Ok(SnapshotRow {
                id: r.try_get("id")?,
                encounter_id: r.try_get("encounter_id")?,
                version: r.try_get("version")?,
                kind: r.try_get("kind")?,
                reason: r.try_get("reason")?,
                snapshot_json: r.try_get("snapshot_json")?,
                created_at: r.try_get("created_at")?,
                author_name: r.try_get("author_name")?,
            })
        })
        .collect()
}

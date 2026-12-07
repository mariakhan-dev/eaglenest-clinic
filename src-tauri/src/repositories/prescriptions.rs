use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe, Row, SqliteConnection, SqlitePool};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MedicineRow {
    pub id: String,
    pub display_name: String,
    pub generic_name: String,
    pub strength: String,
    pub form: String,
    pub route: String,
    pub default_instructions: String,
    pub is_favorite: bool,
    pub is_active: bool,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrescriptionRow {
    pub id: String,
    pub encounter_id: String,
    pub patient_id: String,
    pub patient_number: String,
    pub patient_name: String,
    pub doctor_id: Option<String>,
    pub doctor_name: Option<String>,
    pub status: String,
    pub revision: i64,
    pub prescription_no: Option<String>,
    pub diagnosis_text: String,
    pub advice: String,
    pub follow_up_text: String,
    pub notes: String,
    pub finalized_at: Option<String>,
    pub finalized_by: Option<String>,
    pub current_snapshot_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrescriptionItemRow {
    pub id: String,
    pub medicine_id: Option<String>,
    pub medicine_name: String,
    pub generic_name: String,
    pub strength: String,
    pub form: String,
    pub dose: String,
    pub route: String,
    pub frequency: String,
    pub duration: String,
    pub quantity: String,
    pub timing: String,
    pub instructions: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrescriptionSnapshotRow {
    pub id: String,
    pub prescription_id: String,
    pub version: i64,
    pub kind: String,
    pub reason: String,
    pub snapshot_json: String,
    pub created_at: String,
    pub author_name: String,
}

fn map_med(r: sqlx::sqlite::SqliteRow) -> MedicineRow {
    MedicineRow {
        id: r.get("id"),
        display_name: r.get("display_name"),
        generic_name: r.get::<String, _>("generic_name"),
        strength: r.get::<String, _>("strength"),
        form: r.get::<String, _>("form"),
        route: r.get::<String, _>("route"),
        default_instructions: r.get::<String, _>("default_instructions"),
        is_favorite: r.get::<i64, _>("is_favorite") != 0,
        is_active: r.get::<i64, _>("is_active") != 0,
        notes: r.get::<String, _>("notes"),
    }
}

pub async fn list_medicines(
    pool: &SqlitePool,
    search: Option<&str>,
    include_inactive: bool,
) -> Result<Vec<MedicineRow>, sqlx::Error> {
    let q = format!(
        "SELECT id,display_name,generic_name,strength,form,route,default_instructions,is_favorite,is_active,notes
         FROM medicines WHERE (1=1) {} {}
         ORDER BY is_favorite DESC, display_name ASC LIMIT 200",
        if include_inactive { "" } else { "AND is_active=1" },
        if search.filter(|s| !s.trim().is_empty()).is_some() { "AND (lower(display_name) LIKE lower(?) OR lower(generic_name) LIKE lower(?))" } else { "" }
    );
    if let Some(s) = search.filter(|s| !s.trim().is_empty()) {
        let like = format!("%{}%", s.trim());
        let rows = sqlx::query(AssertSqlSafe(q.clone()))
            .bind(&like)
            .bind(&like)
            .fetch_all(pool)
            .await?;
        Ok(rows.into_iter().map(map_med).collect())
    } else {
        let rows = sqlx::query(AssertSqlSafe(q.clone()))
            .fetch_all(pool)
            .await?;
        Ok(rows.into_iter().map(map_med).collect())
    }
}

pub async fn get_medicine(pool: &SqlitePool, id: &str) -> Result<Option<MedicineRow>, sqlx::Error> {
    let row = sqlx::query("SELECT id,display_name,generic_name,strength,form,route,default_instructions,is_favorite,is_active,notes FROM medicines WHERE id=?")
        .bind(id).fetch_optional(pool).await?;
    Ok(row.map(map_med))
}

#[allow(clippy::too_many_arguments)]
pub async fn upsert_medicine(
    conn: &mut SqliteConnection,
    id: &str,
    name: &str,
    generic: &str,
    strength: &str,
    form: &str,
    route: &str,
    instr: &str,
    favorite: bool,
    active: bool,
    notes: &str,
    actor: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO medicines (id,display_name,generic_name,strength,form,route,default_instructions,is_favorite,is_active,notes,created_at,updated_at,created_by,updated_by)
                 VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?)
                 ON CONFLICT(id) DO UPDATE SET display_name=excluded.display_name,generic_name=excluded.generic_name,strength=excluded.strength,form=excluded.form,route=excluded.route,default_instructions=excluded.default_instructions,is_favorite=excluded.is_favorite,is_active=excluded.is_active,notes=excluded.notes,updated_at=excluded.updated_at,updated_by=excluded.updated_by")
        .bind(id).bind(name).bind(generic).bind(strength).bind(form).bind(route).bind(instr).bind(favorite as i64).bind(active as i64).bind(notes).bind(now).bind(now).bind(actor).bind(actor)
        .execute(&mut *conn).await?;
    Ok(())
}

fn map_rx(r: sqlx::sqlite::SqliteRow) -> PrescriptionRow {
    PrescriptionRow {
        id: r.get("id"),
        encounter_id: r.get("encounter_id"),
        patient_id: r.get("patient_id"),
        patient_number: r.get("patient_number"),
        patient_name: r.get("patient_name"),
        doctor_id: r.try_get("doctor_id").ok(),
        doctor_name: r.try_get("doctor_name").ok(),
        status: r.get("status"),
        revision: r.get("revision"),
        prescription_no: r.try_get("prescription_no").ok(),
        diagnosis_text: r.get("diagnosis_text"),
        advice: r.get("advice"),
        follow_up_text: r.get("follow_up_text"),
        notes: r.get("notes"),
        finalized_at: r.try_get("finalized_at").ok(),
        finalized_by: r.try_get("finalized_by").ok(),
        current_snapshot_id: r.try_get("current_snapshot_id").ok(),
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
    }
}

const RX_SELECT: &str = "SELECT p.id,p.encounter_id,p.patient_id,pt.patient_number,pt.full_name as patient_name,p.doctor_id,u.display_name as doctor_name,p.status,p.revision,p.prescription_no,p.diagnosis_text,p.advice,p.follow_up_text,p.notes,p.finalized_at,p.finalized_by,p.current_snapshot_id,p.created_at,p.updated_at FROM prescriptions p JOIN patients pt ON pt.id=p.patient_id LEFT JOIN users u ON u.id=p.doctor_id";

pub async fn list_prescriptions(
    pool: &SqlitePool,
    patient_id: Option<&str>,
    encounter_id: Option<&str>,
) -> Result<Vec<PrescriptionRow>, sqlx::Error> {
    let mut q = String::from(RX_SELECT);
    q.push_str(" WHERE 1=1");
    if patient_id.is_some() {
        q.push_str(" AND p.patient_id=?");
    }
    if encounter_id.is_some() {
        q.push_str(" AND p.encounter_id=?");
    }
    q.push_str(" ORDER BY p.updated_at DESC LIMIT 100");
    let mut query = sqlx::query(AssertSqlSafe(q.clone()));
    if let Some(pid) = patient_id {
        query = query.bind(pid);
    }
    if let Some(eid) = encounter_id {
        query = query.bind(eid);
    }
    let rows = query.fetch_all(pool).await?;
    Ok(rows.into_iter().map(map_rx).collect())
}

pub async fn get_prescription(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<PrescriptionRow>, sqlx::Error> {
    let q = format!("{RX_SELECT} WHERE p.id=?");
    let row = sqlx::query(AssertSqlSafe(q.clone()))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(map_rx))
}

pub async fn get_prescription_conn(
    conn: &mut SqliteConnection,
    id: &str,
) -> Result<Option<PrescriptionRow>, sqlx::Error> {
    let q = format!("{RX_SELECT} WHERE p.id=?");
    let row = sqlx::query(AssertSqlSafe(q.clone()))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(map_rx))
}

fn map_item_row(r: sqlx::sqlite::SqliteRow) -> PrescriptionItemRow {
    PrescriptionItemRow {
        id: r.get("id"),
        medicine_id: r.try_get("medicine_id").ok(),
        medicine_name: r.get("medicine_name"),
        generic_name: r.get::<String, _>("generic_name"),
        strength: r.get::<String, _>("strength"),
        form: r.get::<String, _>("form"),
        dose: r.get::<String, _>("dose"),
        route: r.get::<String, _>("route"),
        frequency: r.get::<String, _>("frequency"),
        duration: r.get::<String, _>("duration"),
        quantity: r.get::<String, _>("quantity"),
        timing: r.get::<String, _>("timing"),
        instructions: r.get::<String, _>("instructions"),
        sort_order: r.get("sort_order"),
    }
}

pub async fn list_items(
    pool: &SqlitePool,
    prescription_id: &str,
) -> Result<Vec<PrescriptionItemRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT id,medicine_id,medicine_name,generic_name,strength,form,dose,route,frequency,duration,quantity,timing,instructions,sort_order FROM prescription_items WHERE prescription_id=? ORDER BY sort_order ASC, rowid ASC")
        .bind(prescription_id).fetch_all(pool).await?;
    Ok(rows.into_iter().map(map_item_row).collect())
}

pub async fn list_items_conn(
    conn: &mut SqliteConnection,
    prescription_id: &str,
) -> Result<Vec<PrescriptionItemRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT id,medicine_id,medicine_name,generic_name,strength,form,dose,route,frequency,duration,quantity,timing,instructions,sort_order FROM prescription_items WHERE prescription_id=? ORDER BY sort_order ASC, rowid ASC")
        .bind(prescription_id).fetch_all(&mut *conn).await?;
    Ok(rows.into_iter().map(map_item_row).collect())
}

pub async fn next_prescription_no(conn: &mut SqliteConnection) -> Result<String, sqlx::Error> {
    let row =
        sqlx::query("SELECT prefix, next_value FROM number_sequences WHERE key='prescriptions'")
            .fetch_one(&mut *conn)
            .await?;
    let prefix: String = row.get("prefix");
    let next: i64 = row.get("next_value");
    sqlx::query(
        "UPDATE number_sequences SET next_value = next_value + 1 WHERE key='prescriptions'",
    )
    .execute(&mut *conn)
    .await?;
    Ok(format!("{prefix}{next}"))
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_prescription(
    conn: &mut SqliteConnection,
    id: &str,
    encounter_id: &str,
    patient_id: &str,
    doctor_id: Option<&str>,
    diagnosis: &str,
    advice: &str,
    follow_up: &str,
    notes: &str,
    actor: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO prescriptions (id,encounter_id,patient_id,doctor_id,status,revision,prescription_no,diagnosis_text,advice,follow_up_text,notes,created_at,updated_at,created_by,updated_by)
                 VALUES (?,?,?,?, 'draft',1,NULL,?,?,?,?,?,?,?,?)")
        .bind(id).bind(encounter_id).bind(patient_id).bind(doctor_id).bind(diagnosis).bind(advice).bind(follow_up).bind(notes).bind(now).bind(now).bind(actor).bind(actor)
        .execute(&mut *conn).await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn update_draft(
    conn: &mut SqliteConnection,
    id: &str,
    expected_revision: i64,
    diagnosis: &str,
    advice: &str,
    follow_up: &str,
    notes: &str,
    actor: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let res = sqlx::query("UPDATE prescriptions SET diagnosis_text=?, advice=?, follow_up_text=?, notes=?, revision=revision+1, updated_at=?, updated_by=? WHERE id=? AND status='draft' AND revision=?")
        .bind(diagnosis).bind(advice).bind(follow_up).bind(notes).bind(now).bind(actor).bind(id).bind(expected_revision)
        .execute(&mut *conn).await?;
    Ok(res.rows_affected())
}

pub async fn delete_items(
    conn: &mut SqliteConnection,
    prescription_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM prescription_items WHERE prescription_id=?")
        .bind(prescription_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_item(
    conn: &mut SqliteConnection,
    id: &str,
    prescription_id: &str,
    medicine_id: Option<&str>,
    name: &str,
    generic: &str,
    strength: &str,
    form: &str,
    dose: &str,
    route: &str,
    frequency: &str,
    duration: &str,
    quantity: &str,
    timing: &str,
    instructions: &str,
    sort_order: i64,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO prescription_items (id,prescription_id,medicine_id,medicine_name,generic_name,strength,form,dose,route,frequency,duration,quantity,timing,instructions,sort_order,created_at,updated_at)
                 VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
        .bind(id).bind(prescription_id).bind(medicine_id).bind(name).bind(generic).bind(strength).bind(form).bind(dose).bind(route).bind(frequency).bind(duration).bind(quantity).bind(timing).bind(instructions).bind(sort_order).bind(now).bind(now)
        .execute(&mut *conn).await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_revision(
    conn: &mut SqliteConnection,
    id: &str,
    prescription_id: &str,
    revision: i64,
    source: &str,
    payload_json: &str,
    actor: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO prescription_revisions (id,prescription_id,revision,saved_at,saved_by,source,payload_json) VALUES (?,?,?,?,?,?,?)")
        .bind(id).bind(prescription_id).bind(revision).bind(now).bind(actor).bind(source).bind(payload_json)
        .execute(&mut *conn).await?;
    Ok(())
}

pub async fn finalize(
    conn: &mut SqliteConnection,
    id: &str,
    expected_revision: i64,
    prescription_no: &str,
    snapshot_id: &str,
    actor: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let res = sqlx::query("UPDATE prescriptions SET status='finalized', prescription_no=?, finalized_at=?, finalized_by=?, current_snapshot_id=?, updated_at=?, updated_by=? WHERE id=? AND status='draft' AND revision=?")
        .bind(prescription_no).bind(now).bind(actor).bind(snapshot_id).bind(now).bind(actor).bind(id).bind(expected_revision)
        .execute(&mut *conn).await?;
    Ok(res.rows_affected())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_snapshot(
    conn: &mut SqliteConnection,
    id: &str,
    prescription_id: &str,
    version: i64,
    kind: &str,
    reason: &str,
    snapshot_json: &str,
    actor: &str,
    author_name: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO prescription_snapshots (id,prescription_id,version,kind,reason,snapshot_json,created_at,created_by,author_name) VALUES (?,?,?,?,?,?,?,?,?)")
        .bind(id).bind(prescription_id).bind(version).bind(kind).bind(reason).bind(snapshot_json).bind(now).bind(actor).bind(author_name)
        .execute(&mut *conn).await?;
    Ok(())
}

pub async fn list_snapshots(
    pool: &SqlitePool,
    prescription_id: &str,
) -> Result<Vec<PrescriptionSnapshotRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT id,prescription_id,version,kind,reason,snapshot_json,created_at,author_name FROM prescription_snapshots WHERE prescription_id=? ORDER BY version DESC")
        .bind(prescription_id).fetch_all(pool).await?;
    Ok(rows
        .into_iter()
        .map(|r| PrescriptionSnapshotRow {
            id: r.get("id"),
            prescription_id: r.get("prescription_id"),
            version: r.get("version"),
            kind: r.get("kind"),
            reason: r.get::<String, _>("reason"),
            snapshot_json: r.get("snapshot_json"),
            created_at: r.get("created_at"),
            author_name: r.get("author_name"),
        })
        .collect())
}

pub async fn mark_amended(
    conn: &mut SqliteConnection,
    id: &str,
    snapshot_id: &str,
    actor: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let res = sqlx::query("UPDATE prescriptions SET status='amended', current_snapshot_id=?, updated_at=?, updated_by=? WHERE id=? AND status IN ('finalized','amended')")
        .bind(snapshot_id).bind(now).bind(actor).bind(id).execute(&mut *conn).await?;
    Ok(res.rows_affected())
}

pub async fn latest_snapshot_version(
    conn: &mut SqliteConnection,
    prescription_id: &str,
) -> Result<i64, sqlx::Error> {
    let v: Option<i64> = sqlx::query_scalar(
        "SELECT MAX(version) FROM prescription_snapshots WHERE prescription_id=?",
    )
    .bind(prescription_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(v.unwrap_or(0))
}

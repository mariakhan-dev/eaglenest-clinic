use serde::{Deserialize, Serialize};
use sqlx::{Row, SqliteConnection, SqlitePool};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvestigationCatalogRow {
    pub id: String,
    pub name: String,
    pub category: String,
    pub code: String,
    pub default_instruction: String,
    pub specimen: String,
    pub is_active: bool,
}

fn map_cat(r: sqlx::sqlite::SqliteRow) -> InvestigationCatalogRow {
    InvestigationCatalogRow {
        id: r.get("id"),
        name: r.get("name"),
        category: r.get("category"),
        code: r.get("code"),
        default_instruction: r.get("default_instruction"),
        specimen: r.get("specimen"),
        is_active: r.get::<i64, _>("is_active") != 0,
    }
}

pub async fn list_catalog(
    pool: &SqlitePool,
    include_inactive: bool,
) -> Result<Vec<InvestigationCatalogRow>, sqlx::Error> {
    let sql = if include_inactive {
        "SELECT * FROM investigation_catalog ORDER BY name"
    } else {
        "SELECT * FROM investigation_catalog WHERE is_active=1 ORDER BY name"
    };
    let rows = sqlx::query(sql).fetch_all(pool).await?;
    Ok(rows.into_iter().map(map_cat).collect())
}

pub struct UpsertCatalog<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub category: &'a str,
    pub code: &'a str,
    pub inst: &'a str,
    pub specimen: &'a str,
    pub active: bool,
    pub now: &'a str,
}

pub async fn upsert_catalog(pool: &SqlitePool, c: &UpsertCatalog<'_>) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO investigation_catalog(id,name,category,code,default_instruction,specimen,is_active,created_at,updated_at) VALUES(?,?,?,?,?,?,?,?,?)
        ON CONFLICT(id) DO UPDATE SET name=excluded.name,category=excluded.category,code=excluded.code,default_instruction=excluded.default_instruction,specimen=excluded.specimen,is_active=excluded.is_active,updated_at=excluded.updated_at")
        .bind(c.id).bind(c.name).bind(c.category).bind(c.code).bind(c.inst).bind(c.specimen).bind(if c.active{1}else{0}).bind(c.now).bind(c.now)
        .execute(pool).await?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvestigationOrderRow {
    pub id: String,
    #[allow(dead_code)]
    pub patient_id: String,
    pub patient_name: String,
    pub patient_number: String,
    pub encounter_id: Option<String>,
    pub doctor_id: Option<String>,
    pub status: String,
    pub clinical_indication: String,
    pub notes: String,
    pub ordered_at: String,
    pub updated_at: String,
    pub reviewed_at: Option<String>,
}

pub async fn list_orders(
    pool: &SqlitePool,
    patient_id: Option<String>,
) -> Result<Vec<InvestigationOrderRow>, sqlx::Error> {
    let rows = if let Some(pid) = patient_id {
        sqlx::query("SELECT o.*, p.full_name as patient_name, p.patient_number FROM investigation_orders o JOIN patients p ON p.id=o.patient_id WHERE o.patient_id=? ORDER BY o.ordered_at DESC").bind(pid).fetch_all(pool).await?
    } else {
        sqlx::query("SELECT o.*, p.full_name as patient_name, p.patient_number FROM investigation_orders o JOIN patients p ON p.id=o.patient_id ORDER BY o.ordered_at DESC LIMIT 200").fetch_all(pool).await?
    };
    Ok(rows
        .into_iter()
        .map(|r| InvestigationOrderRow {
            id: r.get("id"),
            patient_id: r.get("patient_id"),
            patient_name: r.get("patient_name"),
            patient_number: r.get("patient_number"),
            encounter_id: r.get("encounter_id"),
            doctor_id: r.get("doctor_id"),
            status: r.get("status"),
            clinical_indication: r.get("clinical_indication"),
            notes: r.get("notes"),
            ordered_at: r.get("ordered_at"),
            updated_at: r.get("updated_at"),
            reviewed_at: r.get("reviewed_at"),
        })
        .collect())
}

pub struct NewOrder<'a> {
    pub id: &'a str,
    pub patient_id: &'a str,
    pub encounter_id: Option<&'a str>,
    pub doctor_id: Option<&'a str>,
    pub indication: &'a str,
    pub notes: &'a str,
    pub now: &'a str,
}

pub async fn insert_order(
    conn: &mut SqliteConnection,
    o: &NewOrder<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO investigation_orders(id,patient_id,encounter_id,doctor_id,status,clinical_indication,notes,ordered_at,updated_at) VALUES(?,?,?,?, 'ordered',?,?,?,?)")
        .bind(o.id).bind(o.patient_id).bind(o.encounter_id).bind(o.doctor_id).bind(o.indication).bind(o.notes).bind(o.now).bind(o.now)
        .execute(&mut *conn).await?;
    Ok(())
}
pub async fn insert_item(
    conn: &mut SqliteConnection,
    id: &str,
    order_id: &str,
    catalog_id: Option<&str>,
    name: &str,
    inst: &str,
    sort: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO investigation_order_items(id,order_id,catalog_id,item_name,instruction,status,sort_order) VALUES(?,?,?,?,?,'ordered',?)")
        .bind(id).bind(order_id).bind(catalog_id).bind(name).bind(inst).bind(sort).execute(&mut *conn).await?;
    Ok(())
}
pub async fn list_items(
    pool: &SqlitePool,
    order_id: &str,
) -> Result<Vec<sqlx::sqlite::SqliteRow>, sqlx::Error> {
    sqlx::query("SELECT * FROM investigation_order_items WHERE order_id=? ORDER BY sort_order,id")
        .bind(order_id)
        .fetch_all(pool)
        .await
}
pub struct NewResult<'a> {
    pub id: &'a str,
    pub order_id: &'a str,
    pub item_id: Option<&'a str>,
    pub summary: &'a str,
    pub observed: &'a str,
    pub facility: &'a str,
    pub notes: &'a str,
    pub abnormal: &'a str,
    pub aname: &'a str,
    pub apath: &'a str,
    pub amime: &'a str,
    pub asize: i64,
    pub sha: &'a str,
    pub actor: &'a str,
    pub now: &'a str,
}

pub async fn insert_result(
    conn: &mut SqliteConnection,
    r: &NewResult<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO investigation_results(id,order_id,item_id,summary,observed_at,external_facility,notes,abnormal_flag,attachment_name,attachment_path,attachment_mime,attachment_size,attachment_sha256,received_by,received_at) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
        .bind(r.id).bind(r.order_id).bind(r.item_id).bind(r.summary).bind(r.observed).bind(r.facility).bind(r.notes).bind(r.abnormal).bind(r.aname).bind(r.apath).bind(r.amime).bind(r.asize).bind(r.sha).bind(r.actor).bind(r.now)
        .execute(&mut *conn).await?;
    Ok(())
}
pub async fn set_order_status(
    conn: &mut SqliteConnection,
    id: &str,
    status: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE investigation_orders SET status=?, updated_at=? WHERE id=?")
        .bind(status)
        .bind(now)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}
#[allow(dead_code)]
pub async fn mark_result_reviewed(
    conn: &mut SqliteConnection,
    id: &str,
    actor: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE investigation_results SET reviewed_by=?, reviewed_at=? WHERE id=?")
        .bind(actor)
        .bind(now)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}
pub async fn mark_order_reviewed(
    conn: &mut SqliteConnection,
    id: &str,
    actor: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE investigation_orders SET status='reviewed', reviewed_by=?, reviewed_at=?, updated_at=? WHERE id=?").bind(actor).bind(now).bind(now).bind(id).execute(&mut *conn).await?;
    Ok(())
}
pub async fn list_results(
    pool: &SqlitePool,
    order_id: &str,
) -> Result<Vec<sqlx::sqlite::SqliteRow>, sqlx::Error> {
    sqlx::query("SELECT r.*, u.display_name as received_name FROM investigation_results r LEFT JOIN users u ON u.id=r.received_by WHERE r.order_id=? ORDER BY r.received_at DESC").bind(order_id).fetch_all(pool).await
}
pub async fn count_unreviewed(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    let r = sqlx::query(
        "SELECT COUNT(*) as c FROM investigation_orders WHERE status='result_received'",
    )
    .fetch_one(pool)
    .await?;
    Ok(r.get::<i64, _>("c"))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentTemplateRow {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub body: String,
    pub is_active: bool,
}
pub async fn list_templates(pool: &SqlitePool) -> Result<Vec<DocumentTemplateRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT * FROM document_templates ORDER BY kind,name")
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|r| DocumentTemplateRow {
            id: r.get("id"),
            name: r.get("name"),
            kind: r.get("kind"),
            body: r.get("body"),
            is_active: r.get::<i64, _>("is_active") != 0,
        })
        .collect())
}
pub async fn upsert_template(
    pool: &SqlitePool,
    id: &str,
    name: &str,
    kind: &str,
    body: &str,
    active: bool,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO document_templates(id,name,kind,body,is_active,created_at,updated_at) VALUES(?,?,?,?,?,?,?)
      ON CONFLICT(id) DO UPDATE SET name=excluded.name,kind=excluded.kind,body=excluded.body,is_active=excluded.is_active,updated_at=excluded.updated_at")
      .bind(id).bind(name).bind(kind).bind(body).bind(if active{1}else{0}).bind(now).bind(now).execute(pool).await?;
    Ok(())
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClinicalDocumentRow {
    pub id: String,
    pub patient_id: String,
    pub patient_name: String,
    pub patient_number: String,
    pub encounter_id: Option<String>,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub status: String,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
}
pub async fn list_documents(
    pool: &SqlitePool,
    patient_id: Option<String>,
) -> Result<Vec<ClinicalDocumentRow>, sqlx::Error> {
    let rows = if let Some(pid) = patient_id {
        sqlx::query("SELECT d.*, p.full_name as patient_name, p.patient_number FROM clinical_documents d JOIN patients p ON p.id=d.patient_id WHERE d.patient_id=? ORDER BY d.updated_at DESC").bind(pid).fetch_all(pool).await?
    } else {
        sqlx::query("SELECT d.*, p.full_name as patient_name, p.patient_number FROM clinical_documents d JOIN patients p ON p.id=d.patient_id ORDER BY d.updated_at DESC LIMIT 200").fetch_all(pool).await?
    };
    Ok(rows
        .into_iter()
        .map(|r| ClinicalDocumentRow {
            id: r.get("id"),
            patient_id: r.get("patient_id"),
            patient_name: r.get("patient_name"),
            patient_number: r.get("patient_number"),
            encounter_id: r.get("encounter_id"),
            kind: r.get("kind"),
            title: r.get("title"),
            body: r.get("body"),
            status: r.get("status"),
            revision: r.get("revision"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        })
        .collect())
}
pub struct NewDocument<'a> {
    pub id: &'a str,
    pub patient_id: &'a str,
    pub encounter_id: Option<&'a str>,
    pub template_id: Option<&'a str>,
    pub kind: &'a str,
    pub title: &'a str,
    pub body: &'a str,
    pub actor: &'a str,
    pub now: &'a str,
}

pub async fn insert_document(
    conn: &mut SqliteConnection,
    d: &NewDocument<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO clinical_documents(id,patient_id,encounter_id,template_id,kind,title,body,status,revision,created_by,created_at,updated_at) VALUES(?,?,?,?,?,?,?,'draft',1,?,?,?)")
      .bind(d.id).bind(d.patient_id).bind(d.encounter_id).bind(d.template_id).bind(d.kind).bind(d.title).bind(d.body).bind(d.actor).bind(d.now).bind(d.now).execute(&mut *conn).await?;
    Ok(())
}
pub async fn finalize_document(
    conn: &mut SqliteConnection,
    id: &str,
    body: &str,
    snapshot: &str,
    actor: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE clinical_documents SET body=?, status='finalized', snapshot_json=?, finalized_at=?, finalized_by=?, updated_at=? WHERE id=? AND status='draft'")
      .bind(body).bind(snapshot).bind(now).bind(actor).bind(now).bind(id).execute(&mut *conn).await?;
    Ok(r.rows_affected())
}
pub async fn amend_document(
    conn: &mut SqliteConnection,
    id: &str,
    body: &str,
    reason: &str,
    snapshot: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE clinical_documents SET body=?, status='amended', amended_reason=?, snapshot_json=?, revision=revision+1, updated_at=? WHERE id=? AND status IN ('finalized','amended')")
      .bind(body).bind(reason).bind(snapshot).bind(now).bind(id).execute(&mut *conn).await?;
    Ok(r.rows_affected())
}
pub async fn get_document(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<sqlx::sqlite::SqliteRow>, sqlx::Error> {
    sqlx::query("SELECT d.*, p.full_name as patient_name, p.patient_number FROM clinical_documents d JOIN patients p ON p.id=d.patient_id WHERE d.id=?").bind(id).fetch_optional(pool).await
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferralRow {
    pub id: String,
    pub patient_id: String,
    pub patient_name: String,
    pub patient_number: String,
    pub encounter_id: Option<String>,
    pub referred_to: String,
    pub specialty: String,
    pub reason: String,
    pub urgency: String,
    pub summary: String,
    pub status: String,
    pub created_at: String,
}
pub struct NewReferral<'a> {
    pub id: &'a str,
    pub patient_id: &'a str,
    pub encounter_id: Option<&'a str>,
    pub to: &'a str,
    pub specialty: &'a str,
    pub reason: &'a str,
    pub urgency: &'a str,
    pub summary: &'a str,
    pub actor: &'a str,
    pub now: &'a str,
}

pub async fn insert_referral(
    conn: &mut SqliteConnection,
    r: &NewReferral<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO referrals(id,patient_id,encounter_id,referred_to,specialty,reason,urgency,summary,status,created_by,created_at,updated_at) VALUES(?,?,?,?,?,?,?,?,'open',?,?,?)")
      .bind(r.id).bind(r.patient_id).bind(r.encounter_id).bind(r.to).bind(r.specialty).bind(r.reason).bind(r.urgency).bind(r.summary).bind(r.actor).bind(r.now).bind(r.now).execute(&mut *conn).await?;
    Ok(())
}
pub async fn list_referrals(
    pool: &SqlitePool,
    patient_id: Option<String>,
) -> Result<Vec<ReferralRow>, sqlx::Error> {
    let rows = if let Some(pid) = patient_id {
        sqlx::query("SELECT r.*, p.full_name as patient_name, p.patient_number FROM referrals r JOIN patients p ON p.id=r.patient_id WHERE r.patient_id=? ORDER BY r.created_at DESC").bind(pid).fetch_all(pool).await?
    } else {
        sqlx::query("SELECT r.*, p.full_name as patient_name, p.patient_number FROM referrals r JOIN patients p ON p.id=r.patient_id ORDER BY r.created_at DESC LIMIT 200").fetch_all(pool).await?
    };
    Ok(rows
        .into_iter()
        .map(|r| ReferralRow {
            id: r.get("id"),
            patient_id: r.get("patient_id"),
            patient_name: r.get("patient_name"),
            patient_number: r.get("patient_number"),
            encounter_id: r.get("encounter_id"),
            referred_to: r.get("referred_to"),
            specialty: r.get("specialty"),
            reason: r.get("reason"),
            urgency: r.get("urgency"),
            summary: r.get("summary"),
            status: r.get("status"),
            created_at: r.get("created_at"),
        })
        .collect())
}
pub async fn set_referral_status(
    conn: &mut SqliteConnection,
    id: &str,
    status: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE referrals SET status=?, updated_at=? WHERE id=?")
        .bind(status)
        .bind(now)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

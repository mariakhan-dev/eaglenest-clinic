use sqlx::{Row, SqliteConnection, SqlitePool};

#[derive(Debug, Clone)]
pub struct TemplateRow {
    pub id: String,
    pub name: String,
    pub purpose: String,
    pub language: String,
    pub body: String,
    pub is_active: bool,
    pub is_default: bool,
}
#[derive(Debug, Clone)]
pub struct ReminderRow {
    pub id: String,
    pub source_type: String,
    pub _source_id: String,
    pub patient_id: String,
    pub patient_name: String,
    pub patient_number: String,
    pub phone: String,
    pub due_at: String,
    pub status: String,
    pub message_hint: String,
    pub whatsapp_consent: bool,
    pub whatsapp_opt_out: bool,
}
#[derive(Debug, Clone)]
pub struct CommRow {
    pub id: String,
    pub patient_id: Option<String>,
    pub reminder_id: Option<String>,
    pub template_id: Option<String>,
    pub phone: String,
    pub status: String,
    pub reason: String,
    pub created_at: String,
}

pub async fn list_templates(pool: &SqlitePool) -> Result<Vec<TemplateRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT id,name,purpose,language,body,is_active,is_default FROM whatsapp_templates ORDER BY purpose, language, name").fetch_all(pool).await?;
    Ok(rows
        .into_iter()
        .map(|r| TemplateRow {
            id: r.get("id"),
            name: r.get("name"),
            purpose: r.get("purpose"),
            language: r.get("language"),
            body: r.get("body"),
            is_active: r.get::<i64, _>("is_active") != 0,
            is_default: r.get::<i64, _>("is_default") != 0,
        })
        .collect())
}
pub struct UpsertTemplate<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub purpose: &'a str,
    pub language: &'a str,
    pub body: &'a str,
    pub is_active: bool,
    pub is_default: bool,
    pub now: &'a str,
}
pub async fn upsert_template(pool: &SqlitePool, t: &UpsertTemplate<'_>) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO whatsapp_templates(id,name,purpose,language,body,is_active,is_default,created_at,updated_at) VALUES(?,?,?,?,?,?,?,?,?)
      ON CONFLICT(id) DO UPDATE SET name=excluded.name,purpose=excluded.purpose,language=excluded.language,body=excluded.body,is_active=excluded.is_active,is_default=excluded.is_default,updated_at=excluded.updated_at")
      .bind(t.id).bind(t.name).bind(t.purpose).bind(t.language).bind(t.body).bind(if t.is_active{1}else{0}).bind(if t.is_default{1}else{0}).bind(t.now).bind(t.now).execute(pool).await?;
    Ok(())
}
pub async fn find_template(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<TemplateRow>, sqlx::Error> {
    let r = sqlx::query("SELECT id,name,purpose,language,body,is_active,is_default FROM whatsapp_templates WHERE id=?").bind(id).fetch_optional(pool).await?;
    Ok(r.map(|r| TemplateRow {
        id: r.get("id"),
        name: r.get("name"),
        purpose: r.get("purpose"),
        language: r.get("language"),
        body: r.get("body"),
        is_active: r.get::<i64, _>("is_active") != 0,
        is_default: r.get::<i64, _>("is_default") != 0,
    }))
}
pub async fn default_template_for(
    pool: &SqlitePool,
    purpose: &str,
    language: &str,
) -> Result<Option<TemplateRow>, sqlx::Error> {
    let r = sqlx::query("SELECT id,name,purpose,language,body,is_active,is_default FROM whatsapp_templates WHERE purpose=? AND language=? AND is_active=1 ORDER BY is_default DESC, updated_at DESC LIMIT 1")
      .bind(purpose).bind(language).fetch_optional(pool).await?;
    Ok(r.map(|r| TemplateRow {
        id: r.get("id"),
        name: r.get("name"),
        purpose: r.get("purpose"),
        language: r.get("language"),
        body: r.get("body"),
        is_active: r.get::<i64, _>("is_active") != 0,
        is_default: r.get::<i64, _>("is_default") != 0,
    }))
}

fn map_reminder(r: sqlx::sqlite::SqliteRow) -> ReminderRow {
    ReminderRow {
        id: r.get("id"),
        source_type: r.get("source_type"),
        _source_id: r.get("source_id"),
        patient_id: r.get("patient_id"),
        patient_name: r.get("patient_name"),
        patient_number: r.get("patient_number"),
        phone: r.get::<String, _>("phone"),
        due_at: r.get("due_at"),
        status: r.get("status"),
        message_hint: r.get("message_hint"),
        whatsapp_consent: r.get::<i64, _>("whatsapp_consent") != 0,
        whatsapp_opt_out: r.get::<i64, _>("whatsapp_opt_out") != 0,
    }
}

pub async fn list_reminders(
    pool: &SqlitePool,
    status: Option<&str>,
    limit: i64,
) -> Result<Vec<ReminderRow>, sqlx::Error> {
    let rows = match status {
        Some(s) if !s.trim().is_empty() => sqlx::query(
            "SELECT r.id,r.source_type,r.source_id,r.patient_id,p.full_name as patient_name,p.patient_number,p.phone,r.due_at,r.status,r.message_hint,p.whatsapp_consent,p.whatsapp_opt_out FROM reminder_jobs r JOIN patients p ON p.id=r.patient_id WHERE r.status=? ORDER BY r.due_at ASC LIMIT ?"
        ).bind(s).bind(limit).fetch_all(pool).await?,
        _ => sqlx::query(
            "SELECT r.id,r.source_type,r.source_id,r.patient_id,p.full_name as patient_name,p.patient_number,p.phone,r.due_at,r.status,r.message_hint,p.whatsapp_consent,p.whatsapp_opt_out FROM reminder_jobs r JOIN patients p ON p.id=r.patient_id ORDER BY CASE r.status WHEN 'pending' THEN 0 WHEN 'prepared' THEN 1 WHEN 'opened' THEN 2 ELSE 3 END, r.due_at ASC LIMIT ?"
        ).bind(limit).fetch_all(pool).await?,
    };
    Ok(rows.into_iter().map(map_reminder).collect())
}
pub async fn get_reminder(pool: &SqlitePool, id: &str) -> Result<Option<ReminderRow>, sqlx::Error> {
    let r = sqlx::query("SELECT r.id,r.source_type,r.source_id,r.patient_id,p.full_name as patient_name,p.patient_number,p.phone,r.due_at,r.status,r.message_hint,p.whatsapp_consent,p.whatsapp_opt_out
        FROM reminder_jobs r JOIN patients p ON p.id=r.patient_id WHERE r.id=?").bind(id).fetch_optional(pool).await?;
    Ok(r.map(|r| ReminderRow {
        id: r.get("id"),
        source_type: r.get("source_type"),
        _source_id: r.get("source_id"),
        patient_id: r.get("patient_id"),
        patient_name: r.get("patient_name"),
        patient_number: r.get("patient_number"),
        phone: r.get::<String, _>("phone"),
        due_at: r.get("due_at"),
        status: r.get("status"),
        message_hint: r.get("message_hint"),
        whatsapp_consent: r.get::<i64, _>("whatsapp_consent") != 0,
        whatsapp_opt_out: r.get::<i64, _>("whatsapp_opt_out") != 0,
    }))
}
pub async fn set_reminder_status(
    conn: &mut SqliteConnection,
    id: &str,
    status: &str,
    actor: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE reminder_jobs SET status=?, updated_at=?, resolved_at=CASE WHEN ? IN ('manually_sent','skipped','failed','cancelled','expired') THEN ? ELSE resolved_at END, resolved_by=CASE WHEN ? IN ('manually_sent','skipped','failed','cancelled','expired') THEN ? ELSE resolved_by END WHERE id=?")
      .bind(status).bind(now).bind(status).bind(now).bind(status).bind(actor).bind(id).execute(&mut *conn).await?;
    Ok(r.rows_affected())
}
pub struct NewComm<'a> {
    pub id: &'a str,
    pub patient_id: Option<&'a str>,
    pub reminder_id: Option<&'a str>,
    pub template_id: Option<&'a str>,
    pub phone: &'a str,
    pub rendered: &'a str,
    pub status: &'a str,
    pub reason: &'a str,
    pub actor: &'a str,
    pub now: &'a str,
}
pub async fn insert_comm(conn: &mut SqliteConnection, c: &NewComm<'_>) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO communication_log(id,patient_id,reminder_id,template_id,channel,phone,rendered_message,status,reason,actor_id,created_at) VALUES(?,?,?,?, 'whatsapp_manual',?,?,?,?,?,?)")
      .bind(c.id).bind(c.patient_id).bind(c.reminder_id).bind(c.template_id).bind(c.phone).bind(c.rendered).bind(c.status).bind(c.reason).bind(c.actor).bind(c.now).execute(&mut *conn).await?;
    Ok(())
}
pub async fn list_comm(pool: &SqlitePool, limit: i64) -> Result<Vec<CommRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT id,patient_id,reminder_id,template_id,phone,status,reason,created_at FROM communication_log ORDER BY created_at DESC LIMIT ?").bind(limit).fetch_all(pool).await?;
    Ok(rows
        .into_iter()
        .map(|r| CommRow {
            id: r.get("id"),
            patient_id: r.get("patient_id"),
            reminder_id: r.get("reminder_id"),
            template_id: r.get("template_id"),
            phone: r.get("phone"),
            status: r.get("status"),
            reason: r.get("reason"),
            created_at: r.get("created_at"),
        })
        .collect())
}

pub async fn get_setting(pool: &SqlitePool, key: &str) -> Result<Option<String>, sqlx::Error> {
    let r = sqlx::query_scalar("SELECT value FROM settings WHERE key=?")
        .bind(key)
        .fetch_optional(pool)
        .await?;
    Ok(r)
}

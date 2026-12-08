use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_id;
use crate::domain::whatsapp as rules;
use crate::repositories::{audit, whatsapp};
use sqlx::SqlitePool;

fn t(r: whatsapp::TemplateRow) -> rules::WhatsappTemplateDto {
    rules::WhatsappTemplateDto {
        id: r.id,
        name: r.name,
        purpose: r.purpose,
        language: r.language,
        body: r.body,
        is_active: r.is_active,
        is_default: r.is_default,
    }
}

pub async fn list_templates(
    pool: &SqlitePool,
) -> Result<Vec<rules::WhatsappTemplateDto>, AppError> {
    Ok(whatsapp::list_templates(pool)
        .await?
        .into_iter()
        .map(t)
        .collect())
}

pub async fn upsert_template(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: rules::UpsertTemplateRequest,
    correlation_id: &str,
) -> Result<rules::WhatsappTemplateDto, AppError> {
    let name = req.name.trim();
    if name.is_empty() {
        return Err(AppError::validation("Template name is required.")
            .field("name", "Template name is required."));
    }
    let body = req.body.trim();
    if body.is_empty() {
        return Err(AppError::validation("Template body is required.")
            .field("body", "Template body is required."));
    }
    let id = req.id.unwrap_or_else(new_id);
    let now = to_storage_timestamp(SystemClock.now_utc());
    whatsapp::upsert_template(
        pool,
        &whatsapp::UpsertTemplate {
            id: &id,
            name,
            purpose: req.purpose.trim(),
            language: req.language.trim(),
            body,
            is_active: req.is_active,
            is_default: req.is_default,
            now: &now,
        },
    )
    .await?;
    let mut tx = pool.begin().await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "whatsapp.template.upsert",
            target_type: Some("whatsapp_template"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!("Saved WhatsApp template {name}."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(rules::WhatsappTemplateDto {
        id,
        name: name.to_string(),
        purpose: req.purpose,
        language: req.language,
        body: body.to_string(),
        is_active: req.is_active,
        is_default: req.is_default,
    })
}

pub async fn list_reminders(
    pool: &SqlitePool,
    status: Option<&str>,
) -> Result<Vec<serde_json::Value>, AppError> {
    let rows = whatsapp::list_reminders(pool, status, 200).await?;
    Ok(rows.into_iter().map(|r| serde_json::json!({"id":r.id,"sourceType":r.source_type,"patientId":r.patient_id,"patientName":r.patient_name,"patientNumber":r.patient_number,"phone":r.phone,"dueAt":r.due_at,"status":r.status,"messageHint":r.message_hint,"whatsappConsent":r.whatsapp_consent,"whatsappOptOut":r.whatsapp_opt_out})).collect())
}

pub async fn prepare_reminder_message(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: rules::PrepareReminderRequest,
    correlation_id: &str,
) -> Result<rules::PreparedMessageDto, AppError> {
    let r = whatsapp::get_reminder(pool, &req.reminder_id)
        .await?
        .ok_or_else(|| AppError::not_found("Reminder not found."))?;
    if r.whatsapp_opt_out {
        return Err(AppError::conflict(
            "This patient has opted out of WhatsApp messages.",
        ));
    }
    if r.phone.trim().is_empty() {
        return Err(AppError::validation("Patient phone number is missing.")
            .field("phone", "Patient phone number is missing."));
    }
    let clinic_name = whatsapp::get_setting(pool, "clinic.name")
        .await?
        .unwrap_or_else(|| "Clinic".into());
    let clinic_phone = whatsapp::get_setting(pool, "clinic.phone")
        .await?
        .unwrap_or_default();
    let (purpose, lang) = if r.source_type == "appointment" {
        ("appointment_reminder", "en")
    } else {
        ("follow_up", "en")
    };
    let tpl = match req.template_id.as_deref() {
        Some(id) => whatsapp::find_template(pool, id)
            .await?
            .ok_or_else(|| AppError::not_found("Template not found."))?,
        None => whatsapp::default_template_for(pool, purpose, lang)
            .await?
            .ok_or_else(|| {
                AppError::not_found(
                    "No default template found for this reminder. Add a template first.",
                )
            })?,
    };
    let (date, time) = r.due_at.split_once('T').unwrap_or((&r.due_at, ""));
    let vars: Vec<(&str, &str)> = vec![
        ("patientName", &r.patient_name),
        ("clinicName", &clinic_name),
        ("clinicPhone", &clinic_phone),
        ("appointmentDate", date),
        ("appointmentTime", time),
        ("followUpDate", date),
        ("token", ""),
        ("doctorName", ""),
        ("balance", ""),
    ];
    let message = rules::render_template(&tpl.body, &vars)
        .map_err(|m| AppError::validation(&m).field("template", m))?;
    let wa_url = rules::wa_me_url(&r.phone, &message)
        .map_err(|m| AppError::validation(&m).field("phone", m))?;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    whatsapp::set_reminder_status(&mut tx, &r.id, "prepared", &actor.id, &now).await?;
    whatsapp::insert_comm(
        &mut tx,
        &whatsapp::NewComm {
            id: &new_id(),
            patient_id: Some(&r.patient_id),
            reminder_id: Some(&r.id),
            template_id: Some(&tpl.id),
            phone: &r.phone,
            rendered: &message,
            status: "prepared",
            reason: "",
            actor: &actor.id,
            now: &now,
        },
    )
    .await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "whatsapp.reminder.prepare",
            target_type: Some("reminder_job"),
            target_id: Some(&r.id),
            outcome: "success",
            summary: &format!(
                "Prepared WhatsApp message for {} (not sent).",
                r.patient_name
            ),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(rules::PreparedMessageDto {
        reminder_id: r.id,
        patient_id: r.patient_id,
        patient_name: r.patient_name,
        phone: r.phone,
        message,
        template_id: Some(tpl.id),
        wa_url,
    })
}

pub async fn mark_communication(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: rules::MarkCommunicationRequest,
    correlation_id: &str,
) -> Result<(), AppError> {
    let status = req.status.trim().to_lowercase();
    if !matches!(
        status.as_str(),
        "opened" | "manually_sent" | "skipped" | "failed" | "copied"
    ) {
        return Err(AppError::validation("Invalid communication status.")
            .field("status", "Invalid communication status."));
    }
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    if let Some(ref rid) = req.reminder_id {
        // never mark as sent automatically; only record explicit human outcome
        let mapped = match status.as_str() {
            "opened" => "opened",
            "manually_sent" => "manually_sent",
            "skipped" => "skipped",
            "failed" => "failed",
            "copied" => "prepared",
            _ => "prepared",
        };
        whatsapp::set_reminder_status(&mut tx, rid, mapped, &actor.id, &now).await?;
    }
    whatsapp::insert_comm(
        &mut tx,
        &whatsapp::NewComm {
            id: &new_id(),
            patient_id: req.patient_id.as_deref(),
            reminder_id: req.reminder_id.as_deref(),
            template_id: req.template_id.as_deref(),
            phone: &req.phone,
            rendered: &req.rendered_message,
            status: &status,
            reason: &req.reason,
            actor: &actor.id,
            now: &now,
        },
    )
    .await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "whatsapp.communication.mark",
            target_type: Some("communication"),
            target_id: req.reminder_id.as_deref(),
            outcome: "success",
            summary: &format!("WhatsApp manual outcome recorded: {status} (no automatic send)."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn list_communication_log(
    pool: &SqlitePool,
) -> Result<Vec<rules::CommunicationLogDto>, AppError> {
    Ok(whatsapp::list_comm(pool, 200)
        .await?
        .into_iter()
        .map(|r| rules::CommunicationLogDto {
            id: r.id,
            patient_id: r.patient_id,
            reminder_id: r.reminder_id,
            template_id: r.template_id,
            phone: r.phone,
            status: r.status,
            reason: r.reason,
            created_at: r.created_at,
        })
        .collect())
}

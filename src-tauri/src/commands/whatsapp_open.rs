use crate::application::error::AppError;
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_correlation_id;
use crate::repositories::audit;
use crate::AppState;
use std::str::FromStr;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

#[tauri::command]
pub async fn open_whatsapp_url(
    app: AppHandle,
    state: State<'_, AppState>,
    request: crate::domain::whatsapp::OpenWhatsappRequest,
) -> Result<(), CommandError> {
    let url = request.url;
    let reminder_id = request.reminder_id;
    let patient_id = request.patient_id;
    let template_id = request.template_id;
    let phone = request.phone;
    let rendered_message = request.rendered_message;
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("reminders.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    // Narrow allowlist: only WhatsApp wa.me/api.whatsapp.com https links. No automatic send.
    let parsed = tauri::Url::from_str(&url).map_err(|_| {
        CommandError::from_app(
            AppError::validation("Invalid WhatsApp URL.").field("url", "Invalid WhatsApp URL."),
            correlation_id.clone(),
            state.logger(),
        )
    })?;
    let host = parsed.host_str().unwrap_or_default();
    let ok = parsed.scheme() == "https"
        && (host == "wa.me" || host == "api.whatsapp.com" || host == "www.whatsapp.com");
    if !ok {
        return Err(CommandError::from_app(
            AppError::validation("Only approved WhatsApp links can be opened.")
                .field("url", "Only approved WhatsApp links can be opened."),
            correlation_id,
            state.logger(),
        ));
    }
    app.opener()
        .open_url(parsed.as_str(), None::<&str>)
        .map_err(|e| {
            CommandError::from_app(
                AppError::internal(format!("Could not open WhatsApp: {e}")),
                correlation_id.clone(),
                state.logger(),
            )
        })?;
    // record opened (manual action; not sent)
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await.map_err(|e| {
        CommandError::from_app(AppError::from(e), correlation_id.clone(), state.logger())
    })?;
    if let Some(ref rid) = reminder_id {
        let _ = crate::repositories::whatsapp::set_reminder_status(
            &mut tx, rid, "opened", &actor.id, &now,
        )
        .await;
    }
    let _ = crate::repositories::whatsapp::insert_comm(
        &mut tx,
        &crate::repositories::whatsapp::NewComm {
            id: &crate::domain::ids::new_id(),
            patient_id: patient_id.as_deref(),
            reminder_id: reminder_id.as_deref(),
            template_id: template_id.as_deref(),
            phone: &phone,
            rendered: &rendered_message,
            status: "opened",
            reason: "User opened WhatsApp link (not sent)",
            actor: &actor.id,
            now: &now,
        },
    )
    .await;
    let _ = audit::insert(
        &mut tx,
        &crate::domain::ids::new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "whatsapp.open",
            target_type: Some("reminder_job"),
            target_id: reminder_id.as_deref(),
            outcome: "success",
            summary: "Opened WhatsApp link for manual sending (no automatic send).",
            correlation_id: Some(&correlation_id),
        },
    )
    .await;
    tx.commit()
        .await
        .map_err(|e| CommandError::from_app(AppError::from(e), correlation_id, state.logger()))?;
    Ok(())
}

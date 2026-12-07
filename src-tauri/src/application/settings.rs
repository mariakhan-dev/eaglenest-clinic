//! Clinic profile and security settings.

use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::auth::{
    validate_clinic_name, validate_inactivity_minutes, validate_optional_phone,
};
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_id;
use crate::repositories::{audit, settings};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ClinicProfile {
    pub name: String,
    pub phone: String,
    pub address: String,
    pub registration_text: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateClinicProfileRequest {
    pub name: String,
    pub phone: String,
    pub address: String,
    pub registration_text: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SecuritySettings {
    pub inactivity_minutes: i64,
}

pub async fn clinic_profile(pool: &SqlitePool) -> Result<ClinicProfile, AppError> {
    let values = settings::get_many(
        pool,
        &[
            "clinic.name",
            "clinic.phone",
            "clinic.address",
            "clinic.registration",
        ],
    )
    .await?;

    Ok(ClinicProfile {
        name: values.get("clinic.name").cloned().unwrap_or_default(),
        phone: values.get("clinic.phone").cloned().unwrap_or_default(),
        address: values.get("clinic.address").cloned().unwrap_or_default(),
        registration_text: values
            .get("clinic.registration")
            .cloned()
            .unwrap_or_default(),
    })
}

pub async fn update_clinic_profile(
    pool: &SqlitePool,
    actor: &SessionUser,
    request: UpdateClinicProfileRequest,
    correlation_id: &str,
) -> Result<ClinicProfile, AppError> {
    let profile = ClinicProfile {
        name: request.name.trim().to_string(),
        phone: request.phone.trim().to_string(),
        address: request.address.trim().to_string(),
        registration_text: request.registration_text.trim().to_string(),
    };

    if let Err(message) = validate_clinic_name(&profile.name) {
        return Err(AppError::validation(message).field("name", message));
    }
    if let Err(message) = validate_optional_phone(&profile.phone) {
        return Err(AppError::validation(message).field("phone", message));
    }
    if profile.address.chars().count() > 240 {
        return Err(
            AppError::validation("Address must be 240 characters or fewer.")
                .field("address", "Address must be 240 characters or fewer."),
        );
    }
    if profile.registration_text.chars().count() > 120 {
        return Err(
            AppError::validation("Registration text must be 120 characters or fewer.").field(
                "registrationText",
                "Registration text must be 120 characters or fewer.",
            ),
        );
    }

    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let changes = [
        ("clinic.name", profile.name.as_str(), "name"),
        ("clinic.phone", profile.phone.as_str(), "phone"),
        ("clinic.address", profile.address.as_str(), "address"),
        (
            "clinic.registration",
            profile.registration_text.as_str(),
            "registration",
        ),
    ];

    let mut tx = pool.begin().await?;
    let mut changed_fields: Vec<&str> = Vec::new();
    for (key, value, label) in changes {
        let previous = settings::current_value_conn(&mut tx, key).await?;
        if previous.as_deref() != Some(value) {
            settings::set(
                &mut tx,
                key,
                value,
                &now_text,
                Some(&actor.id),
                Some(correlation_id),
            )
            .await?;
            changed_fields.push(label);
        }
    }

    if changed_fields.is_empty() {
        tx.commit().await?;
        return Ok(profile);
    }

    let summary = format!("Updated clinic profile ({}).", changed_fields.join(", "));
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "settings.clinic.update",
            target_type: Some("settings"),
            target_id: Some("clinic.profile"),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    Ok(profile)
}

pub async fn security_settings(pool: &SqlitePool) -> Result<SecuritySettings, AppError> {
    let minutes = settings::get_i64(
        pool,
        "security.inactivityMinutes",
        super::auth::DEFAULT_INACTIVITY_MINUTES,
    )
    .await?;
    Ok(SecuritySettings {
        inactivity_minutes: minutes,
    })
}

pub async fn update_security_settings(
    pool: &SqlitePool,
    actor: &SessionUser,
    inactivity_minutes: i64,
    correlation_id: &str,
) -> Result<SecuritySettings, AppError> {
    if let Err(message) = validate_inactivity_minutes(inactivity_minutes) {
        return Err(AppError::validation(message).field("inactivityMinutes", message));
    }

    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    settings::set(
        &mut tx,
        "security.inactivityMinutes",
        &inactivity_minutes.to_string(),
        &now_text,
        Some(&actor.id),
        Some(correlation_id),
    )
    .await?;
    let summary = format!("Inactivity lock set to {inactivity_minutes} minutes.");
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "settings.security.update",
            target_type: Some("settings"),
            target_id: Some("security.inactivityMinutes"),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    Ok(SecuritySettings { inactivity_minutes })
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionSettings {
    pub paper_size: String,
    pub footer: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePrescriptionSettingsRequest {
    pub paper_size: String,
    pub footer: String,
}

pub async fn prescription_settings(pool: &SqlitePool) -> Result<PrescriptionSettings, AppError> {
    let values =
        settings::get_many(pool, &["prescription.paperSize", "prescription.footer"]).await?;
    Ok(PrescriptionSettings {
        paper_size: values
            .get("prescription.paperSize")
            .cloned()
            .unwrap_or_else(|| "A5".into()),
        footer: values
            .get("prescription.footer")
            .cloned()
            .unwrap_or_default(),
    })
}

pub async fn update_prescription_settings(
    pool: &SqlitePool,
    actor: &SessionUser,
    request: UpdatePrescriptionSettingsRequest,
    correlation_id: &str,
) -> Result<PrescriptionSettings, AppError> {
    let size = match request.paper_size.as_str() {
        "A4" => "A4",
        _ => "A5",
    }
    .to_string();
    let footer = request.footer.trim().chars().take(300).collect::<String>();
    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    settings::set(
        &mut tx,
        "prescription.paperSize",
        &size,
        &now_text,
        Some(&actor.id),
        Some(correlation_id),
    )
    .await?;
    settings::set(
        &mut tx,
        "prescription.footer",
        &footer,
        &now_text,
        Some(&actor.id),
        Some(correlation_id),
    )
    .await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "settings.prescription.update",
            target_type: Some("settings"),
            target_id: Some("prescription"),
            outcome: "success",
            summary: &format!("Updated prescription settings (paper {size})."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(PrescriptionSettings {
        paper_size: size,
        footer,
    })
}

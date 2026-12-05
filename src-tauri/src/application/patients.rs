//! Patient registration, search, alerts, and archiving.

use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_id;
use crate::domain::patients::{
    age_from_dob, normalize_optional, validate_alert_kind, validate_alert_text,
    validate_date_of_birth, validate_gender, validate_notes, validate_optional_text,
    validate_patient_name, validate_phone,
};
use crate::domain::scheduling::clinic_today;
use crate::repositories::{audit, patients};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PatientDto {
    pub id: String,
    pub patient_number: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub gender: String,
    pub date_of_birth: Option<String>,
    pub age: Option<i64>,
    pub guardian_name: Option<String>,
    pub address: Option<String>,
    pub notes: String,
    pub is_archived: bool,
    pub last_visit_date: Option<String>,
    pub next_appointment_date: Option<String>,
    pub alert_count: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PatientAlertDto {
    pub id: String,
    pub kind: String,
    pub text: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PatientDetailDto {
    pub patient: PatientDto,
    pub alerts: Vec<PatientAlertDto>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePatientRequest {
    pub full_name: String,
    pub phone: String,
    pub gender: String,
    pub date_of_birth: String,
    pub guardian_name: String,
    pub address: String,
    pub notes: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddAlertRequest {
    pub kind: String,
    pub text: String,
}

fn to_dto(row: &patients::PatientRow, today: NaiveDate) -> PatientDto {
    PatientDto {
        id: row.id.clone(),
        patient_number: row.patient_number.clone(),
        full_name: row.full_name.clone(),
        phone: row.phone.clone(),
        gender: row.gender.clone(),
        date_of_birth: row.date_of_birth.clone(),
        age: row
            .date_of_birth
            .as_deref()
            .and_then(|dob| age_from_dob(dob, today)),
        guardian_name: row.guardian_name.clone(),
        address: row.address.clone(),
        notes: row.notes.clone(),
        is_archived: row.is_archived,
        last_visit_date: None,
        next_appointment_date: None,
        alert_count: 0,
        created_at: row.created_at.clone(),
    }
}

fn list_row_to_dto(row: &patients::PatientListRow, today: NaiveDate) -> PatientDto {
    let mut dto = to_dto(&row.patient, today);
    dto.last_visit_date = row.last_visit_date.clone();
    dto.next_appointment_date = row.next_appointment_date.clone();
    dto.alert_count = row.alert_count;
    dto
}

fn alert_to_dto(row: &patients::AlertRow) -> PatientAlertDto {
    PatientAlertDto {
        id: row.id.clone(),
        kind: row.kind.clone(),
        text: row.text.clone(),
        created_at: row.created_at.clone(),
    }
}

pub async fn list_patients(
    pool: &SqlitePool,
    search: Option<&str>,
    include_archived: bool,
    limit: i64,
) -> Result<Vec<PatientDto>, AppError> {
    let today = clinic_today(SystemClock.now_utc());
    let today_date = NaiveDate::parse_from_str(&today, "%Y-%m-%d")
        .map_err(|error| AppError::internal(format!("clinic date parse: {error}")))?;
    let rows = patients::list(pool, search, include_archived, &today, limit).await?;
    Ok(rows
        .iter()
        .map(|row| list_row_to_dto(row, today_date))
        .collect())
}

pub async fn get_patient(
    pool: &SqlitePool,
    patient_id: &str,
) -> Result<PatientDetailDto, AppError> {
    let today_text = clinic_today(SystemClock.now_utc());
    let today = NaiveDate::parse_from_str(&today_text, "%Y-%m-%d")
        .map_err(|error| AppError::internal(format!("clinic date parse: {error}")))?;

    let row = patients::find_by_id(pool, patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("That patient no longer exists."))?;
    let alerts = patients::list_alerts(pool, patient_id).await?;

    Ok(PatientDetailDto {
        patient: to_dto(&row, today),
        alerts: alerts.iter().map(alert_to_dto).collect(),
    })
}

pub async fn create_patient(
    pool: &SqlitePool,
    actor: &SessionUser,
    request: CreatePatientRequest,
    correlation_id: &str,
) -> Result<PatientDto, AppError> {
    let full_name = request.full_name.trim().to_string();
    let phone = normalize_optional(&request.phone);
    let guardian_name = normalize_optional(&request.guardian_name);
    let address = normalize_optional(&request.address);
    let notes = request.notes.trim().to_string();
    let gender = request.gender.trim().to_string();

    let today_text = clinic_today(SystemClock.now_utc());
    let today = NaiveDate::parse_from_str(&today_text, "%Y-%m-%d")
        .map_err(|error| AppError::internal(format!("clinic date parse: {error}")))?;

    if let Err(message) = validate_patient_name(&full_name) {
        return Err(AppError::validation(message).field("fullName", message));
    }
    if let Err(message) = validate_phone(phone.as_deref().unwrap_or("")) {
        return Err(AppError::validation(message).field("phone", message));
    }
    if let Err(message) = validate_gender(&gender) {
        return Err(AppError::validation(message).field("gender", message));
    }
    if let Err(message) = validate_date_of_birth(&request.date_of_birth, today) {
        return Err(AppError::validation(message).field("dateOfBirth", message));
    }
    if let Err(message) =
        validate_optional_text(guardian_name.as_deref().unwrap_or(""), "guardianName")
    {
        return Err(AppError::validation(message).field("guardianName", message));
    }
    if let Err(message) = validate_optional_text(address.as_deref().unwrap_or(""), "address") {
        return Err(AppError::validation(message).field("address", message));
    }
    if let Err(message) = validate_notes(&notes) {
        return Err(AppError::validation(message).field("notes", message));
    }

    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let patient_id = new_id();
    let date_of_birth = normalize_optional(&request.date_of_birth);

    let mut tx = pool.begin().await?;
    let number = patients::next_patient_number(&mut tx).await?;
    patients::insert(
        &mut tx,
        &patient_id,
        patients::NewPatient {
            patient_number: &number,
            full_name: &full_name,
            phone: phone.as_deref(),
            gender: &gender,
            date_of_birth: date_of_birth.as_deref(),
            guardian_name: guardian_name.as_deref(),
            address: address.as_deref(),
            notes: &notes,
            created_by: &actor.id,
        },
        &now_text,
    )
    .await?;

    let summary = format!("Registered patient {number}.");
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "patients.create",
            target_type: Some("patient"),
            target_id: Some(&patient_id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    let row = patients::find_by_id(pool, &patient_id)
        .await?
        .ok_or_else(|| AppError::internal("created patient row missing"))?;
    Ok(to_dto(&row, today))
}

pub async fn add_patient_alert(
    pool: &SqlitePool,
    actor: &SessionUser,
    patient_id: &str,
    request: AddAlertRequest,
    correlation_id: &str,
) -> Result<PatientAlertDto, AppError> {
    let kind = request.kind.trim().to_string();
    let text = request.text.trim().to_string();
    if let Err(message) = validate_alert_kind(&kind) {
        return Err(AppError::validation(message).field("kind", message));
    }
    if let Err(message) = validate_alert_text(&text) {
        return Err(AppError::validation(message).field("text", message));
    }

    let patient = patients::find_by_id(pool, patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("That patient no longer exists."))?;

    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let alert_id = new_id();
    let mut tx = pool.begin().await?;
    patients::insert_alert(
        &mut tx, &alert_id, patient_id, &kind, &text, &actor.id, &now_text,
    )
    .await?;

    let summary = format!("Added {kind} alert to {}.", patient.patient_number);
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "patients.alert.add",
            target_type: Some("patient"),
            target_id: Some(patient_id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    let alerts = patients::list_alerts(pool, patient_id).await?;
    alerts
        .iter()
        .find(|row| row.id == alert_id)
        .map(alert_to_dto)
        .ok_or_else(|| AppError::internal("created alert row missing"))
}

pub async fn update_patient(
    pool: &SqlitePool,
    actor: &SessionUser,
    patient_id: &str,
    request: CreatePatientRequest,
    correlation_id: &str,
) -> Result<PatientDto, AppError> {
    let existing = patients::find_by_id(pool, patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("That patient record no longer exists."))?;

    let full_name = request.full_name.trim().to_string();
    let phone = normalize_optional(&request.phone);
    let gender = request.gender.trim().to_lowercase();
    let date_of_birth = normalize_optional(&request.date_of_birth);
    let guardian_name = normalize_optional(&request.guardian_name);
    let address = normalize_optional(&request.address);
    let notes = request.notes.trim().to_string();
    let now = SystemClock.now_utc();
    let now_text = to_storage_timestamp(now);
    let today = NaiveDate::parse_from_str(&clinic_today(now), "%Y-%m-%d")
        .unwrap_or_else(|_| NaiveDate::from_ymd_opt(1970, 1, 1).unwrap());

    if let Err(message) = validate_patient_name(&full_name) {
        return Err(AppError::validation(message).field("fullName", message));
    }
    if let Err(message) = validate_phone(phone.as_deref().unwrap_or_default()) {
        return Err(AppError::validation(message).field("phone", message));
    }
    if let Err(message) = validate_gender(&gender) {
        return Err(AppError::validation(message).field("gender", message));
    }
    if let Err(message) =
        validate_date_of_birth(date_of_birth.as_deref().unwrap_or_default(), today)
    {
        return Err(AppError::validation(message).field("dateOfBirth", message));
    }
    if let Err(message) =
        validate_optional_text(guardian_name.as_deref().unwrap_or_default(), "guardianName")
    {
        return Err(AppError::validation(message).field("guardianName", message));
    }
    if let Err(message) = validate_optional_text(address.as_deref().unwrap_or_default(), "address")
    {
        return Err(AppError::validation(message).field("address", message));
    }
    if let Err(message) = validate_notes(&notes) {
        return Err(AppError::validation(message).field("notes", message));
    }

    let mut tx = pool.begin().await?;
    let changed = patients::update(
        &mut tx,
        &existing.id,
        &patients::NewPatient {
            patient_number: &existing.patient_number,
            full_name: &full_name,
            phone: phone.as_deref(),
            gender: &gender,
            date_of_birth: date_of_birth.as_deref(),
            guardian_name: guardian_name.as_deref(),
            address: address.as_deref(),
            notes: &notes,
            created_by: &actor.id,
        },
        &now_text,
    )
    .await?;
    if changed == 0 {
        return Err(AppError::not_found("That patient record no longer exists."));
    }
    let summary = format!(
        "Updated patient {} ({}).",
        full_name, existing.patient_number
    );
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "patients.update",
            target_type: Some("patient"),
            target_id: Some(&existing.id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    let updated = patients::find_by_id(pool, patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("That patient record no longer exists."))?;
    Ok(to_dto(&updated, today))
}

pub async fn set_patient_archived(
    pool: &SqlitePool,
    actor: &SessionUser,
    patient_id: &str,
    archived: bool,
    correlation_id: &str,
) -> Result<PatientDto, AppError> {
    let patient = patients::find_by_id(pool, patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("That patient no longer exists."))?;

    let now_text = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let changed =
        patients::set_archived(&mut tx, patient_id, archived, &actor.id, &now_text).await?;
    if changed == 0 {
        return Err(AppError::not_found("That patient no longer exists."));
    }

    let verb = if archived { "Archived" } else { "Restored" };
    let summary = format!("{verb} patient {}.", patient.patient_number);
    audit::insert(
        &mut tx,
        &new_id(),
        &now_text,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "patients.archive",
            target_type: Some("patient"),
            target_id: Some(patient_id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    let today_text = clinic_today(SystemClock.now_utc());
    let today = NaiveDate::parse_from_str(&today_text, "%Y-%m-%d")
        .map_err(|error| AppError::internal(format!("clinic date parse: {error}")))?;
    let row = patients::find_by_id(pool, patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("That patient no longer exists."))?;
    Ok(to_dto(&row, today))
}

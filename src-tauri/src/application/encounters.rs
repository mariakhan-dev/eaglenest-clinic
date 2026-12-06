use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::encounters::{self as rules, normalize_vitals, Vitals};
use crate::domain::ids::new_id;
use crate::repositories::{appointments, audit, encounters, followups, patients, users};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EncounterDto {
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
    pub vitals: Vitals,
    pub follow_up_date: Option<String>,
    pub follow_up_reason: String,
    pub finalized_at: Option<String>,
    pub finalized_by: Option<String>,
    pub current_snapshot_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EncounterSnapshotDto {
    pub id: String,
    pub encounter_id: String,
    pub version: i64,
    pub kind: String,
    pub reason: String,
    pub snapshot: EncounterDto,
    pub created_at: String,
    pub author_name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveEncounterDraftRequest {
    pub encounter_id: Option<String>,
    pub patient_id: String,
    pub appointment_id: Option<String>,
    pub doctor_id: Option<String>,
    pub expected_revision: Option<i64>,
    pub chief_complaint: String,
    pub history: String,
    pub examination: String,
    pub assessment: String,
    pub diagnosis: String,
    pub plan: String,
    pub advice: String,
    pub notes: String,
    pub vitals: Vitals,
    pub follow_up_date: Option<String>,
    pub follow_up_reason: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinalizeEncounterRequest {
    pub encounter_id: String,
    pub expected_revision: i64,
    pub complete_appointment: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AmendEncounterRequest {
    pub encounter_id: String,
    pub reason: String,
    pub chief_complaint: String,
    pub history: String,
    pub examination: String,
    pub assessment: String,
    pub diagnosis: String,
    pub plan: String,
    pub advice: String,
    pub notes: String,
    pub vitals: Vitals,
    pub follow_up_date: Option<String>,
    pub follow_up_reason: String,
}

fn parse_vitals(json: &str) -> Vitals {
    serde_json::from_str(json).unwrap_or_default()
}

fn to_dto(row: &encounters::EncounterRow) -> EncounterDto {
    EncounterDto {
        id: row.id.clone(),
        patient_id: row.patient_id.clone(),
        patient_number: row.patient_number.clone(),
        patient_name: row.patient_name.clone(),
        appointment_id: row.appointment_id.clone(),
        doctor_id: row.doctor_id.clone(),
        doctor_name: row.doctor_name.clone(),
        status: row.status.clone(),
        revision: row.revision,
        chief_complaint: row.chief_complaint.clone(),
        history: row.history.clone(),
        examination: row.examination.clone(),
        assessment: row.assessment.clone(),
        diagnosis: row.diagnosis.clone(),
        plan: row.plan.clone(),
        advice: row.advice.clone(),
        notes: row.notes.clone(),
        vitals: parse_vitals(&row.vitals_json),
        follow_up_date: row.follow_up_date.clone(),
        follow_up_reason: row.follow_up_reason.clone(),
        finalized_at: row.finalized_at.clone(),
        finalized_by: row.finalized_by.clone(),
        current_snapshot_id: row.current_snapshot_id.clone(),
        created_at: row.created_at.clone(),
        updated_at: row.updated_at.clone(),
    }
}

fn payload_json(dto: &EncounterDto) -> Result<String, AppError> {
    serde_json::to_string(dto)
        .map_err(|e| AppError::internal(format!("snapshot serialize failed: {e}")))
}

struct Normalized {
    chief_complaint: String,
    history: String,
    examination: String,
    assessment: String,
    diagnosis: String,
    plan: String,
    advice: String,
    notes: String,
    follow_up_date: Option<String>,
    follow_up_reason: String,
    vitals: Vitals,
    vitals_json: String,
}
#[allow(clippy::too_many_arguments)]
fn normalize(
    req_cc: &str,
    req_h: &str,
    req_ex: &str,
    req_as: &str,
    req_dx: &str,
    req_plan: &str,
    req_advice: &str,
    req_notes: &str,
    req_follow_up_date: Option<&str>,
    req_follow_up_reason: &str,
    req_vitals: Vitals,
) -> Result<Normalized, AppError> {
    let follow_up_date = req_follow_up_date
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string);
    if let Some(d) = follow_up_date.as_deref() {
        if let Err(m) = rules::validate_follow_up_date(d) {
            return Err(AppError::validation(m).field("followUpDate", m));
        }
    }
    let vitals = normalize_vitals(req_vitals);
    let vitals_json =
        serde_json::to_string(&vitals).map_err(|e| AppError::internal(e.to_string()))?;
    Ok(Normalized {
        chief_complaint: rules::normalize_text(req_cc, 4000),
        history: rules::normalize_text(req_h, 8000),
        examination: rules::normalize_text(req_ex, 8000),
        assessment: rules::normalize_text(req_as, 4000),
        diagnosis: rules::normalize_text(req_dx, 2000),
        plan: rules::normalize_text(req_plan, 4000),
        advice: rules::normalize_text(req_advice, 4000),
        notes: rules::normalize_text(req_notes, 8000),
        follow_up_date,
        follow_up_reason: rules::normalize_text(req_follow_up_reason, 500),
        vitals,
        vitals_json,
    })
}

async fn ensure_patient(
    pool: &SqlitePool,
    patient_id: &str,
) -> Result<patients::PatientRow, AppError> {
    patients::find_by_id(pool, patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("That patient record no longer exists."))
}
async fn ensure_doctor_if_any(pool: &SqlitePool, doctor_id: Option<&str>) -> Result<(), AppError> {
    if let Some(id) = doctor_id.filter(|v| !v.trim().is_empty()) {
        let user = users::find_by_id(pool, id).await?.ok_or_else(|| {
            AppError::validation("Choose a valid doctor/staff member.")
                .field("doctorId", "Choose a valid doctor/staff member.")
        })?;
        if !user.is_active {
            return Err(
                AppError::validation("Choose an active doctor/staff member.")
                    .field("doctorId", "Choose an active doctor/staff member."),
            );
        }
    }
    Ok(())
}
async fn ensure_appointment_if_any(
    pool: &SqlitePool,
    appointment_id: Option<&str>,
    patient_id: &str,
) -> Result<Option<appointments::AppointmentRow>, AppError> {
    let Some(id) = appointment_id.filter(|v| !v.trim().is_empty()) else {
        return Ok(None);
    };
    let appt = appointments::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("That appointment no longer exists."))?;
    if appt.patient_id != patient_id {
        return Err(
            AppError::conflict("The selected appointment belongs to a different patient.")
                .field("appointmentId", "Choose an appointment for this patient."),
        );
    }
    Ok(Some(appt))
}

pub async fn list_encounters(
    pool: &SqlitePool,
    patient_id: Option<&str>,
) -> Result<Vec<EncounterDto>, AppError> {
    Ok(encounters::list(pool, patient_id, 100)
        .await?
        .iter()
        .map(to_dto)
        .collect())
}
pub async fn get_encounter(
    pool: &SqlitePool,
    encounter_id: &str,
) -> Result<EncounterDto, AppError> {
    let row = encounters::find_by_id(pool, encounter_id)
        .await?
        .ok_or_else(|| AppError::not_found("That encounter no longer exists."))?;
    Ok(to_dto(&row))
}
pub async fn list_encounter_snapshots(
    pool: &SqlitePool,
    encounter_id: &str,
) -> Result<Vec<EncounterSnapshotDto>, AppError> {
    let _ = get_encounter(pool, encounter_id).await?;
    let rows = encounters::list_snapshots(pool, encounter_id).await?;
    rows.into_iter()
        .map(|r| {
            let snapshot: EncounterDto = serde_json::from_str(&r.snapshot_json)
                .map_err(|e| AppError::internal(format!("snapshot parse failed: {e}")))?;
            Ok(EncounterSnapshotDto {
                id: r.id,
                encounter_id: r.encounter_id,
                version: r.version,
                kind: r.kind,
                reason: r.reason,
                snapshot,
                created_at: r.created_at,
                author_name: r.author_name,
            })
        })
        .collect()
}

pub async fn save_encounter_draft(
    pool: &SqlitePool,
    actor: &SessionUser,
    mut request: SaveEncounterDraftRequest,
    correlation_id: &str,
) -> Result<EncounterDto, AppError> {
    let patient = ensure_patient(pool, &request.patient_id).await?;
    ensure_doctor_if_any(pool, request.doctor_id.as_deref()).await?;
    let appt =
        ensure_appointment_if_any(pool, request.appointment_id.as_deref(), &patient.id).await?;
    if let Some(a) = &appt {
        if let Some(doc) = request
            .doctor_id
            .as_deref()
            .filter(|v| !v.trim().is_empty())
        {
            if doc != a.doctor_id {
                return Err(AppError::conflict(
                    "The selected doctor does not match the appointment.",
                )
                .field("doctorId", "Doctor must match the appointment."));
            }
        } else {
            request.doctor_id = Some(a.doctor_id.clone());
        }
    }
    let n = normalize(
        &request.chief_complaint,
        &request.history,
        &request.examination,
        &request.assessment,
        &request.diagnosis,
        &request.plan,
        &request.advice,
        &request.notes,
        request.follow_up_date.as_deref(),
        &request.follow_up_reason,
        request.vitals.clone(),
    )?;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;

    let (encounter_id, revision, source) = if let Some(id) = request
        .encounter_id
        .as_deref()
        .filter(|v| !v.trim().is_empty())
    {
        let existing = encounters::find_by_id(pool, id)
            .await?
            .ok_or_else(|| AppError::not_found("That encounter no longer exists."))?;
        if !rules::can_edit_draft(&existing.status) {
            return Err(AppError::conflict(
                "Only draft encounters can be edited. Finalized encounters must be amended.",
            ));
        }
        let expected = request.expected_revision.ok_or_else(|| {
            AppError::validation("The encounter revision is required.")
                .field("expectedRevision", "The encounter revision is required.")
        })?;
        let changed = encounters::update_draft(
            &mut tx,
            &existing.id,
            expected,
            &encounters::EncounterUpdate {
                chief_complaint: &n.chief_complaint,
                history: &n.history,
                examination: &n.examination,
                assessment: &n.assessment,
                diagnosis: &n.diagnosis,
                plan: &n.plan,
                advice: &n.advice,
                notes: &n.notes,
                vitals_json: &n.vitals_json,
                follow_up_date: n.follow_up_date.as_deref(),
                follow_up_reason: &n.follow_up_reason,
                updated_by: &actor.id,
            },
            &now,
        )
        .await?;
        if changed == 0 {
            return Err(AppError::conflict(
                "This encounter was changed by someone else. Reload it before saving.",
            ));
        }
        (existing.id, expected + 1, "autosave")
    } else {
        let id = new_id();
        encounters::insert(
            &mut tx,
            &id,
            &encounters::NewEncounter {
                patient_id: &patient.id,
                appointment_id: request
                    .appointment_id
                    .as_deref()
                    .filter(|v| !v.trim().is_empty()),
                doctor_id: request
                    .doctor_id
                    .as_deref()
                    .filter(|v| !v.trim().is_empty()),
                chief_complaint: &n.chief_complaint,
                history: &n.history,
                examination: &n.examination,
                assessment: &n.assessment,
                diagnosis: &n.diagnosis,
                plan: &n.plan,
                advice: &n.advice,
                notes: &n.notes,
                vitals_json: &n.vitals_json,
                follow_up_date: n.follow_up_date.as_deref(),
                follow_up_reason: &n.follow_up_reason,
                created_by: &actor.id,
            },
            &now,
        )
        .await?;
        if let Some(a) = appt.as_ref() {
            if matches!(a.status.as_str(), "waiting" | "called") {
                appointments::set_status(&mut tx, &a.id, "in_consultation", None, &actor.id, &now)
                    .await?;
                appointments::insert_event(
                    &mut tx,
                    &new_id(),
                    &a.id,
                    "in_consultation",
                    Some(&a.status),
                    Some("in_consultation"),
                    "Encounter started",
                    &actor.id,
                    &actor.display_name,
                    &now,
                )
                .await?;
            }
        }
        (id, 1, "create")
    };

    let dto = EncounterDto {
        id: encounter_id.clone(),
        patient_id: patient.id.clone(),
        patient_number: patient.patient_number.clone(),
        patient_name: patient.full_name.clone(),
        appointment_id: request
            .appointment_id
            .clone()
            .filter(|v| !v.trim().is_empty()),
        doctor_id: request.doctor_id.clone().filter(|v| !v.trim().is_empty()),
        doctor_name: None,
        status: "draft".into(),
        revision,
        chief_complaint: n.chief_complaint,
        history: n.history,
        examination: n.examination,
        assessment: n.assessment,
        diagnosis: n.diagnosis,
        plan: n.plan,
        advice: n.advice,
        notes: n.notes,
        vitals: n.vitals,
        follow_up_date: n.follow_up_date,
        follow_up_reason: n.follow_up_reason,
        finalized_at: None,
        finalized_by: None,
        current_snapshot_id: None,
        created_at: now.clone(),
        updated_at: now.clone(),
    };
    encounters::insert_revision(
        &mut tx,
        &new_id(),
        &encounter_id,
        revision,
        source,
        &payload_json(&dto)?,
        &actor.id,
        &now,
    )
    .await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: if source == "create" {
                "encounters.create"
            } else {
                "encounters.autosave"
            },
            target_type: Some("encounter"),
            target_id: Some(&encounter_id),
            outcome: "success",
            summary: &format!(
                "Saved encounter draft (rev {revision}) for {} ({}).",
                patient.full_name, patient.patient_number
            ),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    get_encounter(pool, &encounter_id).await
}

pub async fn finalize_encounter(
    pool: &SqlitePool,
    actor: &SessionUser,
    request: FinalizeEncounterRequest,
    correlation_id: &str,
) -> Result<EncounterDto, AppError> {
    let existing = encounters::find_by_id(pool, &request.encounter_id)
        .await?
        .ok_or_else(|| AppError::not_found("That encounter no longer exists."))?;
    if !rules::can_finalize(&existing.status) {
        return Err(AppError::conflict(
            "Only draft encounters can be finalized.",
        ));
    }
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let snapshot_id = new_id();
    let version = encounters::next_snapshot_version(&mut tx, &existing.id).await?;
    let mut dto = to_dto(&existing);
    dto.status = "finalized".into();
    dto.finalized_at = Some(now.clone());
    dto.finalized_by = Some(actor.id.clone());
    dto.current_snapshot_id = Some(snapshot_id.clone());
    let snapshot_json = payload_json(&dto)?;
    encounters::insert_snapshot(
        &mut tx,
        &snapshot_id,
        &existing.id,
        version,
        "finalized",
        "",
        &snapshot_json,
        &actor.id,
        &actor.display_name,
        &now,
    )
    .await?;
    let changed = encounters::finalize(
        &mut tx,
        &existing.id,
        request.expected_revision,
        &snapshot_id,
        &actor.id,
        &now,
    )
    .await?;
    if changed == 0 {
        return Err(AppError::conflict(
            "This encounter was changed by someone else. Reload it before finalizing.",
        ));
    }

    // Optional follow-up creation (deferred from Phase 4): create a local follow-up record when finalized with a date.
    if let Some(due_date) = existing
        .follow_up_date
        .as_deref()
        .filter(|v| !v.trim().is_empty())
    {
        let reason = if existing.follow_up_reason.trim().is_empty() {
            "Follow-up after visit".to_string()
        } else {
            existing.follow_up_reason.clone()
        };
        let fu_id = new_id();
        sqlx::query("INSERT INTO follow_ups (id, patient_id, doctor_id, source_appointment_id, source_encounter_id, due_date, reason, status, created_at, updated_at, created_by, updated_by) VALUES (?, ?, ?, ?, ?, ?, ?, 'due', ?, ?, ?, ?)")
            .bind(&fu_id).bind(&existing.patient_id).bind(existing.doctor_id.as_deref()).bind(existing.appointment_id.as_deref()).bind(&existing.id).bind(due_date).bind(&reason)
            .bind(&now).bind(&now).bind(&actor.id).bind(&actor.id)
            .execute(&mut *tx).await?;
        // manual-local reminder job (no auto send)
        let reminder_id = new_id();
        let message_hint = format!(
            "Follow-up reminder for {} on {}.",
            existing.patient_name, due_date
        );
        sqlx::query("INSERT INTO reminder_jobs (id, source_type, source_id, patient_id, doctor_id, due_at, channel, status, message_hint, created_at, updated_at) VALUES (?, 'follow_up', ?, ?, ?, ?, 'whatsapp_manual', 'pending', ?, ?, ?) ON CONFLICT(source_type, source_id, channel) DO NOTHING")
            .bind(&reminder_id).bind(&fu_id).bind(&existing.patient_id).bind(existing.doctor_id.as_deref()).bind(format!("{due_date}T09:00:00+05:00")).bind(&message_hint).bind(&now).bind(&now)
            .execute(&mut *tx).await?;
    }

    // Complete linked appointment when requested (queue completion).
    if request.complete_appointment {
        if let Some(appt_id) = existing.appointment_id.as_deref() {
            if let Some(appt) = appointments::find_by_id(pool, appt_id).await? {
                if matches!(
                    appt.status.as_str(),
                    "waiting" | "called" | "in_consultation"
                ) {
                    appointments::set_status(&mut tx, &appt.id, "completed", None, &actor.id, &now)
                        .await?;
                    appointments::insert_event(
                        &mut tx,
                        &new_id(),
                        &appt.id,
                        "completed",
                        Some(&appt.status),
                        Some("completed"),
                        "Completed from encounter finalization",
                        &actor.id,
                        &actor.display_name,
                        &now,
                    )
                    .await?;
                    followups::cancel_reminders_for_source(&mut tx, "appointment", &appt.id, &now)
                        .await?;
                }
            }
        }
    }

    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "encounters.finalize",
            target_type: Some("encounter"),
            target_id: Some(&existing.id),
            outcome: "success",
            summary: &format!(
                "Finalized encounter for {} ({}), snapshot v{version}.",
                existing.patient_name, existing.patient_number
            ),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    get_encounter(pool, &existing.id).await
}

pub async fn amend_encounter(
    pool: &SqlitePool,
    actor: &SessionUser,
    request: AmendEncounterRequest,
    correlation_id: &str,
) -> Result<EncounterDto, AppError> {
    if let Err(m) = rules::validate_amendment_reason(&request.reason) {
        return Err(AppError::validation(m).field("reason", m));
    }
    let existing = encounters::find_by_id(pool, &request.encounter_id)
        .await?
        .ok_or_else(|| AppError::not_found("That encounter no longer exists."))?;
    if !rules::can_amend(&existing.status) {
        return Err(AppError::conflict(
            "Only finalized encounters can be amended.",
        ));
    }
    let n = normalize(
        &request.chief_complaint,
        &request.history,
        &request.examination,
        &request.assessment,
        &request.diagnosis,
        &request.plan,
        &request.advice,
        &request.notes,
        request.follow_up_date.as_deref(),
        &request.follow_up_reason,
        request.vitals.clone(),
    )?;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let snapshot_id = new_id();
    let version = encounters::next_snapshot_version(&mut tx, &existing.id).await?;
    let dto = EncounterDto {
        id: existing.id.clone(),
        patient_id: existing.patient_id.clone(),
        patient_number: existing.patient_number.clone(),
        patient_name: existing.patient_name.clone(),
        appointment_id: existing.appointment_id.clone(),
        doctor_id: existing.doctor_id.clone(),
        doctor_name: existing.doctor_name.clone(),
        status: "amended".into(),
        revision: existing.revision,
        chief_complaint: n.chief_complaint,
        history: n.history,
        examination: n.examination,
        assessment: n.assessment,
        diagnosis: n.diagnosis,
        plan: n.plan,
        advice: n.advice,
        notes: n.notes,
        vitals: n.vitals,
        follow_up_date: n.follow_up_date,
        follow_up_reason: n.follow_up_reason,
        finalized_at: existing.finalized_at.clone(),
        finalized_by: existing.finalized_by.clone(),
        current_snapshot_id: Some(snapshot_id.clone()),
        created_at: existing.created_at.clone(),
        updated_at: now.clone(),
    };
    let snapshot_json = payload_json(&dto)?;
    encounters::insert_snapshot(
        &mut tx,
        &snapshot_id,
        &existing.id,
        version,
        "amendment",
        request.reason.trim(),
        &snapshot_json,
        &actor.id,
        &actor.display_name,
        &now,
    )
    .await?;
    let changed =
        encounters::mark_amended(&mut tx, &existing.id, &snapshot_id, &actor.id, &now).await?;
    if changed == 0 {
        return Err(AppError::conflict("This encounter could not be amended."));
    }
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "encounters.amend",
            target_type: Some("encounter"),
            target_id: Some(&existing.id),
            outcome: "success",
            summary: &format!(
                "Amended encounter for {} ({}) as snapshot v{version}.",
                existing.patient_name, existing.patient_number
            ),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    get_encounter(pool, &existing.id).await
}

use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_id;
use crate::domain::prescriptions::{self as rules, PrescriptionItem, SafetyWarning};
use crate::repositories::{audit, encounters, patients, prescriptions, settings};
use chrono::Datelike;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MedicineDto {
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionItemDto {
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionDto {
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
    pub items: Vec<PrescriptionItemDto>,
    pub warnings: Vec<SafetyWarning>,
    pub finalized_at: Option<String>,
    pub finalized_by: Option<String>,
    pub current_snapshot_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionSnapshotDto {
    pub id: String,
    pub prescription_id: String,
    pub version: i64,
    pub kind: String,
    pub reason: String,
    pub snapshot: PrescriptionDto,
    pub created_at: String,
    pub author_name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MedicineInput {
    pub id: Option<String>,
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

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionItemInput {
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
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavePrescriptionDraftRequest {
    pub prescription_id: Option<String>,
    pub encounter_id: String,
    pub expected_revision: Option<i64>,
    pub diagnosis_text: String,
    pub advice: String,
    pub follow_up_text: String,
    pub notes: String,
    pub items: Vec<PrescriptionItemInput>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinalizePrescriptionRequest {
    pub prescription_id: String,
    pub expected_revision: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AmendPrescriptionRequest {
    pub prescription_id: String,
    pub reason: String,
    pub diagnosis_text: String,
    pub advice: String,
    pub follow_up_text: String,
    pub notes: String,
    pub items: Vec<PrescriptionItemInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionPrintDto {
    pub prescription: PrescriptionDto,
    pub clinic_name: String,
    pub clinic_phone: String,
    pub clinic_address: String,
    pub clinic_registration: String,
    pub paper_size: String,
    pub footer: String,
    pub patient_age: Option<i64>,
    pub patient_gender: String,
    pub encounter_date: Option<String>,
}

fn map_med(r: prescriptions::MedicineRow) -> MedicineDto {
    MedicineDto {
        id: r.id,
        display_name: r.display_name,
        generic_name: r.generic_name,
        strength: r.strength,
        form: r.form,
        route: r.route,
        default_instructions: r.default_instructions,
        is_favorite: r.is_favorite,
        is_active: r.is_active,
        notes: r.notes,
    }
}
fn map_item(r: prescriptions::PrescriptionItemRow) -> PrescriptionItemDto {
    PrescriptionItemDto {
        id: r.id,
        medicine_id: r.medicine_id,
        medicine_name: r.medicine_name,
        generic_name: r.generic_name,
        strength: r.strength,
        form: r.form,
        dose: r.dose,
        route: r.route,
        frequency: r.frequency,
        duration: r.duration,
        quantity: r.quantity,
        timing: r.timing,
        instructions: r.instructions,
        sort_order: r.sort_order,
    }
}

async fn allergy_alerts(pool: &SqlitePool, patient_id: &str) -> Result<Vec<String>, AppError> {
    let rows = patients::list_alerts(pool, patient_id).await?;
    Ok(rows
        .into_iter()
        .filter(|a| a.kind == "allergy")
        .map(|a| a.text)
        .collect())
}

fn normalize_items(
    items: Vec<PrescriptionItemInput>,
) -> Result<Vec<PrescriptionItemInput>, AppError> {
    let mut out = Vec::new();
    for (i, it) in items.into_iter().enumerate() {
        let name = rules::validate_item_name(&it.medicine_name)
            .map_err(|m| AppError::validation(m).field(&format!("items.{i}.medicineName"), m))?;
        out.push(PrescriptionItemInput {
            medicine_id: it.medicine_id.filter(|s| !s.trim().is_empty()),
            medicine_name: name,
            generic_name: rules::normalize_optional(&it.generic_name, 120),
            strength: rules::normalize_optional(&it.strength, 80),
            form: rules::normalize_optional(&it.form, 60),
            dose: rules::normalize_optional(&it.dose, 60),
            route: rules::normalize_optional(&it.route, 60),
            frequency: rules::normalize_optional(&it.frequency, 80),
            duration: rules::normalize_optional(&it.duration, 60),
            quantity: rules::normalize_optional(&it.quantity, 40),
            timing: rules::normalize_optional(&it.timing, 80),
            instructions: rules::normalize_optional(&it.instructions, 500),
        });
    }
    Ok(out)
}

async fn to_dto(
    pool: &SqlitePool,
    row: prescriptions::PrescriptionRow,
) -> Result<PrescriptionDto, AppError> {
    let items = prescriptions::list_items(pool, &row.id)
        .await?
        .into_iter()
        .map(map_item)
        .collect::<Vec<_>>();
    let alerts = allergy_alerts(pool, &row.patient_id).await?;
    let rule_items: Vec<PrescriptionItem> = items
        .iter()
        .map(|i| PrescriptionItem {
            id: i.id.clone(),
            medicine_id: i.medicine_id.clone(),
            medicine_name: i.medicine_name.clone(),
            generic_name: i.generic_name.clone(),
            strength: i.strength.clone(),
            form: i.form.clone(),
            dose: i.dose.clone(),
            route: i.route.clone(),
            frequency: i.frequency.clone(),
            duration: i.duration.clone(),
            quantity: i.quantity.clone(),
            timing: i.timing.clone(),
            instructions: i.instructions.clone(),
            sort_order: i.sort_order,
        })
        .collect();
    let warnings = rules::compute_allergy_warnings(&rule_items, &alerts);
    Ok(PrescriptionDto {
        id: row.id,
        encounter_id: row.encounter_id,
        patient_id: row.patient_id,
        patient_number: row.patient_number,
        patient_name: row.patient_name,
        doctor_id: row.doctor_id,
        doctor_name: row.doctor_name,
        status: row.status,
        revision: row.revision,
        prescription_no: row.prescription_no,
        diagnosis_text: row.diagnosis_text,
        advice: row.advice,
        follow_up_text: row.follow_up_text,
        notes: row.notes,
        items,
        warnings,
        finalized_at: row.finalized_at,
        finalized_by: row.finalized_by,
        current_snapshot_id: row.current_snapshot_id,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

pub async fn list_medicines(
    pool: &SqlitePool,
    search: Option<String>,
    include_inactive: bool,
) -> Result<Vec<MedicineDto>, AppError> {
    Ok(
        prescriptions::list_medicines(pool, search.as_deref(), include_inactive)
            .await?
            .into_iter()
            .map(map_med)
            .collect(),
    )
}

pub async fn upsert_medicine(
    pool: &SqlitePool,
    actor: &SessionUser,
    input: MedicineInput,
    correlation_id: &str,
) -> Result<MedicineDto, AppError> {
    let name = rules::validate_medicine_name(&input.display_name)
        .map_err(|m| AppError::validation(m).field("displayName", m))?;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let id = input
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(new_id);
    let mut tx = pool.begin().await?;
    prescriptions::upsert_medicine(
        &mut tx,
        &id,
        &name,
        &rules::normalize_optional(&input.generic_name, 120),
        &rules::normalize_optional(&input.strength, 80),
        &rules::normalize_optional(&input.form, 60),
        &rules::normalize_optional(&input.route, 60),
        &rules::normalize_optional(&input.default_instructions, 500),
        input.is_favorite,
        input.is_active,
        &rules::normalize_optional(&input.notes, 500),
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
            action: "prescriptions.medicine.upsert",
            target_type: Some("medicine"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!("Saved medicine {name}."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    let row = prescriptions::get_medicine(pool, &id)
        .await?
        .ok_or_else(|| AppError::not_found("Medicine not found."))?;
    Ok(map_med(row))
}

pub async fn list_prescriptions(
    pool: &SqlitePool,
    patient_id: Option<String>,
    encounter_id: Option<String>,
) -> Result<Vec<PrescriptionDto>, AppError> {
    let rows =
        prescriptions::list_prescriptions(pool, patient_id.as_deref(), encounter_id.as_deref())
            .await?;
    let mut out = Vec::new();
    for r in rows {
        out.push(to_dto(pool, r).await?);
    }
    Ok(out)
}

pub async fn get_prescription(pool: &SqlitePool, id: &str) -> Result<PrescriptionDto, AppError> {
    let row = prescriptions::get_prescription(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Prescription not found."))?;
    to_dto(pool, row).await
}

fn snapshot_json(dto: &PrescriptionDto) -> Result<String, AppError> {
    serde_json::to_string(dto).map_err(|e| {
        let mut err = AppError::internal("Failed to serialize prescription snapshot.");
        err.detail = Some(e.to_string());
        err
    })
}

async fn write_items(
    conn: &mut sqlx::SqliteConnection,
    prescription_id: &str,
    items: &[PrescriptionItemInput],
    now: &str,
) -> Result<(), AppError> {
    prescriptions::delete_items(conn, prescription_id).await?;
    for (idx, it) in items.iter().enumerate() {
        prescriptions::insert_item(
            conn,
            &new_id(),
            prescription_id,
            it.medicine_id.as_deref(),
            &it.medicine_name,
            &it.generic_name,
            &it.strength,
            &it.form,
            &it.dose,
            &it.route,
            &it.frequency,
            &it.duration,
            &it.quantity,
            &it.timing,
            &it.instructions,
            idx as i64,
            now,
        )
        .await?;
    }
    Ok(())
}
pub async fn save_prescription_draft(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: SavePrescriptionDraftRequest,
    correlation_id: &str,
) -> Result<PrescriptionDto, AppError> {
    let now = to_storage_timestamp(SystemClock.now_utc());
    let diagnosis = rules::normalize_optional(&req.diagnosis_text, 1000);
    let advice = rules::normalize_optional(&req.advice, 1000);
    let follow_up = rules::normalize_optional(&req.follow_up_text, 500);
    let notes = rules::normalize_optional(&req.notes, 1000);
    let items = normalize_items(req.items)?;

    let enc = encounters::find_by_id(pool, &req.encounter_id)
        .await?
        .ok_or_else(|| AppError::not_found("Encounter not found."))?;
    if enc.status != "finalized" && enc.status != "amended" {
        return Err(AppError::conflict(
            "Prescription can only be created for a finalized encounter.",
        ));
    }

    let mut tx = pool.begin().await?;
    let (prescription_id, revision, source) = if let Some(id) = req.prescription_id.clone() {
        let existing = prescriptions::get_prescription_conn(&mut tx, &id)
            .await?
            .ok_or_else(|| AppError::not_found("Prescription not found."))?;
        if existing.status != "draft" {
            return Err(AppError::conflict(
                "Only draft prescriptions can be edited.",
            ));
        }
        let expected = req.expected_revision.ok_or_else(|| {
            AppError::validation("expectedRevision is required when saving an existing draft.")
                .field("expectedRevision", "Expected revision is required.")
        })?;
        let affected = prescriptions::update_draft(
            &mut tx, &id, expected, &diagnosis, &advice, &follow_up, &notes, &actor.id, &now,
        )
        .await?;
        if affected == 0 {
            let latest = prescriptions::get_prescription(pool, &id).await?;
            let detail = latest
                .map(|r| format!("latest revision is {}", r.revision))
                .unwrap_or_else(|| "prescription missing".into());
            {
                let mut err = AppError::conflict(
                    "This prescription draft was changed elsewhere. Reload before saving.",
                );
                err.detail = Some(detail);
                return Err(err);
            }
        }
        (id, expected + 1, "manual")
    } else {
        let id = new_id();
        prescriptions::insert_prescription(
            &mut tx,
            &id,
            &enc.id,
            &enc.patient_id,
            enc.doctor_id.as_deref(),
            &diagnosis,
            &advice,
            &follow_up,
            &notes,
            &actor.id,
            &now,
        )
        .await?;
        (id, 1, "create")
    };

    write_items(&mut tx, &prescription_id, &items, &now).await?;
    let payload = serde_json::json!({"revision": revision, "diagnosis": diagnosis, "advice": advice, "followUp": follow_up, "notes": notes, "items": items.iter().map(|i| serde_json::json!({"medicineId":i.medicine_id,"medicineName":i.medicine_name,"genericName":i.generic_name,"strength":i.strength,"form":i.form,"dose":i.dose,"route":i.route,"frequency":i.frequency,"duration":i.duration,"quantity":i.quantity,"timing":i.timing,"instructions":i.instructions})).collect::<Vec<_>>()});
    prescriptions::insert_revision(
        &mut tx,
        &new_id(),
        &prescription_id,
        revision,
        source,
        &payload.to_string(),
        &actor.id,
        &now,
    )
    .await?;

    let row = prescriptions::get_prescription_conn(&mut tx, &prescription_id)
        .await?
        .ok_or_else(|| AppError::internal("Prescription missing after save."))?;
    let summary = format!(
        "Saved prescription draft (rev {revision}) for {} ({}).",
        row.patient_name, row.patient_number
    );
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "prescriptions.save_draft",
            target_type: Some("prescription"),
            target_id: Some(&prescription_id),
            outcome: "success",
            summary: &summary,
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    get_prescription(pool, &prescription_id).await
}

pub async fn finalize_prescription(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: FinalizePrescriptionRequest,
    correlation_id: &str,
) -> Result<PrescriptionDto, AppError> {
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let existing = prescriptions::get_prescription_conn(&mut tx, &req.prescription_id)
        .await?
        .ok_or_else(|| AppError::not_found("Prescription not found."))?;
    if existing.status != "draft" {
        return Err(AppError::conflict(
            "Only draft prescriptions can be finalized.",
        ));
    }
    if existing.revision != req.expected_revision {
        {
            let mut err = AppError::conflict(
                "This prescription draft was changed elsewhere. Reload before finalizing.",
            );
            err.detail = Some(format!("latest revision is {}", existing.revision));
            return Err(err);
        }
    }
    let items = prescriptions::list_items_conn(&mut tx, &req.prescription_id).await?;
    if items.is_empty() {
        return Err(
            AppError::validation("Add at least one medicine/item before finalizing.")
                .field("items", "At least one item is required."),
        );
    }
    let number = prescriptions::next_prescription_no(&mut tx).await?;
    let snapshot_id = new_id();
    // build dto for snapshot (row read not needed; use existing + items)

    // manual dto
    let alerts = allergy_alerts(pool, &existing.patient_id).await?;
    let item_dtos: Vec<PrescriptionItemDto> = items.iter().cloned().map(map_item).collect();
    let rule_items: Vec<PrescriptionItem> = item_dtos
        .iter()
        .map(|i| PrescriptionItem {
            id: i.id.clone(),
            medicine_id: i.medicine_id.clone(),
            medicine_name: i.medicine_name.clone(),
            generic_name: i.generic_name.clone(),
            strength: i.strength.clone(),
            form: i.form.clone(),
            dose: i.dose.clone(),
            route: i.route.clone(),
            frequency: i.frequency.clone(),
            duration: i.duration.clone(),
            quantity: i.quantity.clone(),
            timing: i.timing.clone(),
            instructions: i.instructions.clone(),
            sort_order: i.sort_order,
        })
        .collect();
    let warnings = rules::compute_allergy_warnings(&rule_items, &alerts);
    let mut snap_dto = PrescriptionDto {
        id: existing.id.clone(),
        encounter_id: existing.encounter_id.clone(),
        patient_id: existing.patient_id.clone(),
        patient_number: existing.patient_number.clone(),
        patient_name: existing.patient_name.clone(),
        doctor_id: existing.doctor_id.clone(),
        doctor_name: existing.doctor_name.clone(),
        status: "finalized".into(),
        revision: existing.revision,
        prescription_no: Some(number.clone()),
        diagnosis_text: existing.diagnosis_text.clone(),
        advice: existing.advice.clone(),
        follow_up_text: existing.follow_up_text.clone(),
        notes: existing.notes.clone(),
        items: item_dtos,
        warnings,
        finalized_at: Some(now.clone()),
        finalized_by: Some(actor.id.clone()),
        current_snapshot_id: Some(snapshot_id.clone()),
        created_at: existing.created_at.clone(),
        updated_at: now.clone(),
    };
    let _ = &mut snap_dto;
    let snap_json = snapshot_json(&snap_dto)?;
    let affected = prescriptions::finalize(
        &mut tx,
        &req.prescription_id,
        req.expected_revision,
        &number,
        &snapshot_id,
        &actor.id,
        &now,
    )
    .await?;
    if affected == 0 {
        return Err(AppError::conflict(
            "Prescription changed before finalize. Reload and try again.",
        ));
    }
    prescriptions::insert_snapshot(
        &mut tx,
        &snapshot_id,
        &req.prescription_id,
        1,
        "finalized",
        "",
        &snap_json,
        &actor.id,
        &actor.display_name,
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
            action: "prescriptions.finalize",
            target_type: Some("prescription"),
            target_id: Some(&req.prescription_id),
            outcome: "success",
            summary: &format!(
                "Finalized prescription {number} for {} ({}).",
                existing.patient_name, existing.patient_number
            ),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    snap_dto.status = "finalized".into();
    Ok(snap_dto)
}
pub async fn amend_prescription(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: AmendPrescriptionRequest,
    correlation_id: &str,
) -> Result<PrescriptionDto, AppError> {
    let reason = req.reason.trim();
    if reason.len() < 3 {
        return Err(
            AppError::validation("Amendment reason is required (min 3 characters).")
                .field("reason", "Reason is required."),
        );
    }
    let now = to_storage_timestamp(SystemClock.now_utc());
    let diagnosis = rules::normalize_optional(&req.diagnosis_text, 1000);
    let advice = rules::normalize_optional(&req.advice, 1000);
    let follow_up = rules::normalize_optional(&req.follow_up_text, 500);
    let notes = rules::normalize_optional(&req.notes, 1000);
    let items = normalize_items(req.items)?;
    if items.is_empty() {
        return Err(
            AppError::validation("At least one medicine/item is required.")
                .field("items", "At least one item is required."),
        );
    }

    let mut tx = pool.begin().await?;
    let existing = prescriptions::get_prescription_conn(&mut tx, &req.prescription_id)
        .await?
        .ok_or_else(|| AppError::not_found("Prescription not found."))?;
    if existing.status != "finalized" && existing.status != "amended" {
        return Err(AppError::conflict(
            "Only finalized prescriptions can be amended.",
        ));
    }
    let version = prescriptions::latest_snapshot_version(&mut tx, &req.prescription_id).await? + 1;
    let snapshot_id = new_id();

    let alerts = allergy_alerts(pool, &existing.patient_id).await?;
    let item_dtos: Vec<PrescriptionItemDto> = items
        .iter()
        .enumerate()
        .map(|(i, it)| PrescriptionItemDto {
            id: new_id(),
            medicine_id: it.medicine_id.clone(),
            medicine_name: it.medicine_name.clone(),
            generic_name: it.generic_name.clone(),
            strength: it.strength.clone(),
            form: it.form.clone(),
            dose: it.dose.clone(),
            route: it.route.clone(),
            frequency: it.frequency.clone(),
            duration: it.duration.clone(),
            quantity: it.quantity.clone(),
            timing: it.timing.clone(),
            instructions: it.instructions.clone(),
            sort_order: i as i64,
        })
        .collect();
    let rule_items: Vec<PrescriptionItem> = item_dtos
        .iter()
        .map(|i| PrescriptionItem {
            id: i.id.clone(),
            medicine_id: i.medicine_id.clone(),
            medicine_name: i.medicine_name.clone(),
            generic_name: i.generic_name.clone(),
            strength: i.strength.clone(),
            form: i.form.clone(),
            dose: i.dose.clone(),
            route: i.route.clone(),
            frequency: i.frequency.clone(),
            duration: i.duration.clone(),
            quantity: i.quantity.clone(),
            timing: i.timing.clone(),
            instructions: i.instructions.clone(),
            sort_order: i.sort_order,
        })
        .collect();
    let warnings = rules::compute_allergy_warnings(&rule_items, &alerts);
    let snap_dto = PrescriptionDto {
        id: existing.id.clone(),
        encounter_id: existing.encounter_id.clone(),
        patient_id: existing.patient_id.clone(),
        patient_number: existing.patient_number.clone(),
        patient_name: existing.patient_name.clone(),
        doctor_id: existing.doctor_id.clone(),
        doctor_name: existing.doctor_name.clone(),
        status: "amended".into(),
        revision: existing.revision,
        prescription_no: existing.prescription_no.clone(),
        diagnosis_text: diagnosis.clone(),
        advice: advice.clone(),
        follow_up_text: follow_up.clone(),
        notes: notes.clone(),
        items: item_dtos,
        warnings,
        finalized_at: existing.finalized_at.clone(),
        finalized_by: existing.finalized_by.clone(),
        current_snapshot_id: Some(snapshot_id.clone()),
        created_at: existing.created_at.clone(),
        updated_at: now.clone(),
    };
    let snap_json = snapshot_json(&snap_dto)?;
    prescriptions::insert_snapshot(
        &mut tx,
        &snapshot_id,
        &req.prescription_id,
        version,
        "amendment",
        reason,
        &snap_json,
        &actor.id,
        &actor.display_name,
        &now,
    )
    .await?;
    let affected =
        prescriptions::mark_amended(&mut tx, &req.prescription_id, &snapshot_id, &actor.id, &now)
            .await?;
    if affected == 0 {
        return Err(AppError::conflict("Prescription could not be amended."));
    }
    // also update current content fields for display (snapshot is source of truth for history)
    sqlx::query("UPDATE prescriptions SET diagnosis_text=?, advice=?, follow_up_text=?, notes=?, updated_at=?, updated_by=? WHERE id=?")
        .bind(&diagnosis).bind(&advice).bind(&follow_up).bind(&notes).bind(&now).bind(&actor.id).bind(&req.prescription_id).execute(&mut *tx).await?;
    prescriptions::delete_items(&mut tx, &req.prescription_id).await?;
    for (idx, it) in items.iter().enumerate() {
        prescriptions::insert_item(
            &mut tx,
            &new_id(),
            &req.prescription_id,
            it.medicine_id.as_deref(),
            &it.medicine_name,
            &it.generic_name,
            &it.strength,
            &it.form,
            &it.dose,
            &it.route,
            &it.frequency,
            &it.duration,
            &it.quantity,
            &it.timing,
            &it.instructions,
            idx as i64,
            &now,
        )
        .await?;
    }
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "prescriptions.amend",
            target_type: Some("prescription"),
            target_id: Some(&req.prescription_id),
            outcome: "success",
            summary: &format!(
                "Amended prescription {} as snapshot v{} (reason: {}).",
                existing
                    .prescription_no
                    .clone()
                    .unwrap_or_else(|| req.prescription_id.clone()),
                version,
                reason
            ),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    get_prescription(pool, &req.prescription_id).await
}

pub async fn list_prescription_snapshots(
    pool: &SqlitePool,
    prescription_id: &str,
) -> Result<Vec<PrescriptionSnapshotDto>, AppError> {
    let rows = prescriptions::list_snapshots(pool, prescription_id).await?;
    let mut out = Vec::new();
    for r in rows {
        let snapshot: PrescriptionDto = serde_json::from_str(&r.snapshot_json).map_err(|e| {
            let mut err = AppError::internal("Failed to read prescription snapshot.");
            err.detail = Some(e.to_string());
            err
        })?;
        out.push(PrescriptionSnapshotDto {
            id: r.id,
            prescription_id: r.prescription_id,
            version: r.version,
            kind: r.kind,
            reason: r.reason,
            snapshot,
            created_at: r.created_at,
            author_name: r.author_name,
        });
    }
    Ok(out)
}

pub async fn get_prescription_print(
    pool: &SqlitePool,
    prescription_id: &str,
) -> Result<PrescriptionPrintDto, AppError> {
    let rx = get_prescription(pool, prescription_id).await?;
    let patient = patients::find_by_id(pool, &rx.patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("Patient not found."))?;
    let enc = encounters::find_by_id(pool, &rx.encounter_id)
        .await
        .ok()
        .flatten();
    let clinic_name = settings::get(pool, "clinic.name")
        .await?
        .unwrap_or_default();
    let clinic_phone = settings::get(pool, "clinic.phone")
        .await?
        .unwrap_or_default();
    let clinic_address = settings::get(pool, "clinic.address")
        .await?
        .unwrap_or_default();
    let clinic_registration = settings::get(pool, "clinic.registration")
        .await?
        .unwrap_or_default();
    let paper_size = settings::get(pool, "prescription.paperSize")
        .await?
        .unwrap_or_else(|| "A5".into());
    let footer = settings::get(pool, "prescription.footer")
        .await?
        .unwrap_or_default();
    let age = patient.date_of_birth.as_deref().and_then(|dob| {
        chrono::NaiveDate::parse_from_str(dob, "%Y-%m-%d")
            .ok()
            .and_then(|d| {
                let today_str = crate::domain::scheduling::clinic_today(SystemClock.now_utc());
                let today = chrono::NaiveDate::parse_from_str(&today_str, "%Y-%m-%d").ok()?;
                let mut a = today.year() - d.year();
                if (today.month(), today.day()) < (d.month(), d.day()) {
                    a -= 1;
                }
                Some(a as i64)
            })
    });
    Ok(PrescriptionPrintDto {
        prescription: rx,
        clinic_name,
        clinic_phone,
        clinic_address,
        clinic_registration,
        paper_size,
        footer,
        patient_age: age,
        patient_gender: patient.gender,
        encounter_date: enc.and_then(|e| e.finalized_at.or(Some(e.created_at))),
    })
}

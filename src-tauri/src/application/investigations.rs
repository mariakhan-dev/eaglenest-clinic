use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_id;
use crate::domain::investigations as rules;
use crate::repositories::{audit, investigations, patients};
use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogItemDto {
    pub id: String,
    pub name: String,
    pub category: String,
    pub code: String,
    pub default_instruction: String,
    pub specimen: String,
    pub is_active: bool,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogItemInput {
    pub id: Option<String>,
    pub name: String,
    pub category: String,
    pub code: String,
    pub default_instruction: String,
    pub specimen: String,
    pub is_active: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvestigationItemDto {
    pub id: String,
    pub catalog_id: Option<String>,
    pub item_name: String,
    pub instruction: String,
    pub status: String,
    pub sort_order: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvestigationResultDto {
    pub id: String,
    pub order_id: String,
    pub item_id: Option<String>,
    pub summary: String,
    pub observed_at: String,
    pub external_facility: String,
    pub notes: String,
    pub abnormal_flag: String,
    pub attachment_name: String,
    pub attachment_path: String,
    pub received_at: String,
    pub reviewed_at: Option<String>,
    pub received_name: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvestigationOrderDto {
    pub id: String,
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
    pub items: Vec<InvestigationItemDto>,
    pub results: Vec<InvestigationResultDto>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateOrderRequest {
    pub patient_id: String,
    pub encounter_id: Option<String>,
    pub doctor_id: Option<String>,
    pub clinical_indication: String,
    pub notes: String,
    pub items: Vec<rules::InvestigationItemInput>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddResultRequest {
    pub order_id: String,
    pub item_id: Option<String>,
    pub summary: String,
    pub observed_at: String,
    pub external_facility: String,
    pub notes: String,
    pub abnormal_flag: String,
    pub attachment_name: String,
    pub attachment_path: String,
    pub attachment_mime: String,
    pub attachment_size: i64,
    pub attachment_sha256: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewOrderRequest {
    pub order_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentTemplateDto {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub body: String,
    pub is_active: bool,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentTemplateInput {
    pub id: Option<String>,
    pub name: String,
    pub kind: String,
    pub body: String,
    pub is_active: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClinicalDocumentDto {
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
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDocumentRequest {
    pub patient_id: String,
    pub encounter_id: Option<String>,
    pub template_id: Option<String>,
    pub kind: String,
    pub title: String,
    pub body: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinalizeDocumentRequest {
    pub document_id: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AmendDocumentRequest {
    pub document_id: String,
    pub reason: String,
    pub body: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferralDto {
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
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateReferralRequest {
    pub patient_id: String,
    pub encounter_id: Option<String>,
    pub referred_to: String,
    pub specialty: String,
    pub reason: String,
    pub urgency: String,
    pub summary: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateReferralStatusRequest {
    pub referral_id: String,
    pub status: String,
}

fn map_cat(r: investigations::InvestigationCatalogRow) -> CatalogItemDto {
    CatalogItemDto {
        id: r.id,
        name: r.name,
        category: r.category,
        code: r.code,
        default_instruction: r.default_instruction,
        specimen: r.specimen,
        is_active: r.is_active,
    }
}

pub async fn list_catalog(
    pool: &SqlitePool,
    include_inactive: bool,
) -> Result<Vec<CatalogItemDto>, AppError> {
    Ok(investigations::list_catalog(pool, include_inactive)
        .await?
        .into_iter()
        .map(map_cat)
        .collect())
}

pub async fn upsert_catalog(
    pool: &SqlitePool,
    actor: &SessionUser,
    input: CatalogItemInput,
    correlation_id: &str,
) -> Result<CatalogItemDto, AppError> {
    let name = rules::validate_name(&input.name, "Investigation name")
        .map_err(|m| AppError::validation(&m).field("name", &m))?;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let id = input.id.unwrap_or_else(new_id);
    investigations::upsert_catalog(
        pool,
        &investigations::UpsertCatalog {
            id: &id,
            name: &name,
            category: &rules::normalize(&input.category, 40),
            code: &rules::normalize(&input.code, 40),
            inst: &rules::normalize(&input.default_instruction, 500),
            specimen: &rules::normalize(&input.specimen, 200),
            active: input.is_active,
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
            action: "investigations.catalog.upsert",
            target_type: Some("investigation_catalog"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!("Saved investigation catalog item {name}."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(CatalogItemDto {
        id,
        name,
        category: rules::normalize(&input.category, 40),
        code: rules::normalize(&input.code, 40),
        default_instruction: rules::normalize(&input.default_instruction, 500),
        specimen: rules::normalize(&input.specimen, 200),
        is_active: input.is_active,
    })
}

async fn map_order(
    pool: &SqlitePool,
    row: investigations::InvestigationOrderRow,
) -> Result<InvestigationOrderDto, AppError> {
    let items = investigations::list_items(pool, &row.id)
        .await?
        .into_iter()
        .map(|r| InvestigationItemDto {
            id: r.get("id"),
            catalog_id: r.get("catalog_id"),
            item_name: r.get("item_name"),
            instruction: r.get("instruction"),
            status: r.get("status"),
            sort_order: r.get("sort_order"),
        })
        .collect();
    let results = investigations::list_results(pool, &row.id)
        .await?
        .into_iter()
        .map(|r| InvestigationResultDto {
            id: r.get("id"),
            order_id: r.get("order_id"),
            item_id: r.get("item_id"),
            summary: r.get("summary"),
            observed_at: r.get("observed_at"),
            external_facility: r.get("external_facility"),
            notes: r.get("notes"),
            abnormal_flag: r.get("abnormal_flag"),
            attachment_name: r.get("attachment_name"),
            attachment_path: r.get("attachment_path"),
            received_at: r.get("received_at"),
            reviewed_at: r.get("reviewed_at"),
            received_name: r.get("received_name"),
        })
        .collect();
    Ok(InvestigationOrderDto {
        id: row.id,
        patient_id: row.patient_id,
        patient_name: row.patient_name,
        patient_number: row.patient_number,
        encounter_id: row.encounter_id,
        doctor_id: row.doctor_id,
        status: row.status,
        clinical_indication: row.clinical_indication,
        notes: row.notes,
        ordered_at: row.ordered_at,
        updated_at: row.updated_at,
        reviewed_at: row.reviewed_at,
        items,
        results,
    })
}

pub async fn list_orders(
    pool: &SqlitePool,
    patient_id: Option<String>,
) -> Result<Vec<InvestigationOrderDto>, AppError> {
    let rows = investigations::list_orders(pool, patient_id).await?;
    let mut out = Vec::new();
    for r in rows {
        out.push(map_order(pool, r).await?);
    }
    Ok(out)
}

pub async fn create_order(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: CreateOrderRequest,
    correlation_id: &str,
) -> Result<InvestigationOrderDto, AppError> {
    if req.items.is_empty() {
        return Err(AppError::validation("Add at least one investigation item.")
            .field("items", "Add at least one investigation item."));
    }
    let patient = patients::find_by_id(pool, &req.patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("Patient not found."))?;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let id = new_id();
    investigations::insert_order(
        &mut tx,
        &investigations::NewOrder {
            id: &id,
            patient_id: &req.patient_id,
            encounter_id: req.encounter_id.as_deref(),
            doctor_id: req.doctor_id.as_deref(),
            indication: &rules::normalize(&req.clinical_indication, 500),
            notes: &rules::normalize(&req.notes, 1000),
            now: &now,
        },
    )
    .await?;
    for (i, it) in req.items.iter().enumerate() {
        let name = rules::validate_name(&it.item_name, "Investigation item")
            .map_err(|m| AppError::validation(&m).field("items", &m))?;
        investigations::insert_item(
            &mut tx,
            &new_id(),
            &id,
            it.catalog_id.as_deref(),
            &name,
            &rules::normalize(&it.instruction, 500),
            i as i64,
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
            action: "investigations.order.create",
            target_type: Some("investigation_order"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!(
                "Created investigation order for {} ({}).",
                patient.full_name, patient.patient_number
            ),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    let row = investigations::list_orders(pool, Some(req.patient_id))
        .await?
        .into_iter()
        .find(|r| r.id == id)
        .ok_or_else(|| AppError::internal("Failed to load created order."))?;
    map_order(pool, row).await
}

pub async fn add_result(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: AddResultRequest,
    correlation_id: &str,
) -> Result<(), AppError> {
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    investigations::insert_result(
        &mut tx,
        &investigations::NewResult {
            id: &new_id(),
            order_id: &req.order_id,
            item_id: req.item_id.as_deref(),
            summary: &rules::normalize(&req.summary, 2000),
            observed: &rules::normalize(&req.observed_at, 40),
            facility: &rules::normalize(&req.external_facility, 200),
            notes: &rules::normalize(&req.notes, 1000),
            abnormal: &rules::normalize(&req.abnormal_flag, 80),
            aname: &rules::normalize(&req.attachment_name, 255),
            apath: &rules::normalize(&req.attachment_path, 1024),
            amime: &rules::normalize(&req.attachment_mime, 120),
            asize: req.attachment_size,
            sha: &rules::normalize(&req.attachment_sha256, 128),
            actor: &actor.id,
            now: &now,
        },
    )
    .await?;
    investigations::set_order_status(&mut tx, &req.order_id, "result_received", &now).await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "investigations.result.add",
            target_type: Some("investigation_order"),
            target_id: Some(&req.order_id),
            outcome: "success",
            summary: "Investigation result recorded (manual review required).",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn review_order(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: ReviewOrderRequest,
    correlation_id: &str,
) -> Result<(), AppError> {
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    investigations::mark_order_reviewed(&mut tx, &req.order_id, &actor.id, &now).await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "investigations.order.review",
            target_type: Some("investigation_order"),
            target_id: Some(&req.order_id),
            outcome: "success",
            summary: "Investigation order marked reviewed.",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn list_templates(pool: &SqlitePool) -> Result<Vec<DocumentTemplateDto>, AppError> {
    Ok(investigations::list_templates(pool)
        .await?
        .into_iter()
        .map(|r| DocumentTemplateDto {
            id: r.id,
            name: r.name,
            kind: r.kind,
            body: r.body,
            is_active: r.is_active,
        })
        .collect())
}
pub async fn upsert_template(
    pool: &SqlitePool,
    actor: &SessionUser,
    input: DocumentTemplateInput,
    correlation_id: &str,
) -> Result<DocumentTemplateDto, AppError> {
    let name = rules::validate_name(&input.name, "Template name")
        .map_err(|m| AppError::validation(&m).field("name", &m))?;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let id = input.id.unwrap_or_else(new_id);
    investigations::upsert_template(
        pool,
        &id,
        &name,
        &rules::normalize(&input.kind, 40),
        &input.body,
        input.is_active,
        &now,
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
            action: "documents.template.upsert",
            target_type: Some("document_template"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!("Saved document template {name}."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(DocumentTemplateDto {
        id,
        name,
        kind: rules::normalize(&input.kind, 40),
        body: input.body,
        is_active: input.is_active,
    })
}

pub async fn list_documents(
    pool: &SqlitePool,
    patient_id: Option<String>,
) -> Result<Vec<ClinicalDocumentDto>, AppError> {
    Ok(investigations::list_documents(pool, patient_id)
        .await?
        .into_iter()
        .map(|r| ClinicalDocumentDto {
            id: r.id,
            patient_id: r.patient_id,
            patient_name: r.patient_name,
            patient_number: r.patient_number,
            encounter_id: r.encounter_id,
            kind: r.kind,
            title: r.title,
            body: r.body,
            status: r.status,
            revision: r.revision,
            created_at: r.created_at,
            updated_at: r.updated_at,
        })
        .collect())
}

pub async fn create_document(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: CreateDocumentRequest,
    correlation_id: &str,
) -> Result<ClinicalDocumentDto, AppError> {
    let patient = patients::find_by_id(pool, &req.patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("Patient not found."))?;
    let title = rules::validate_name(&req.title, "Document title")
        .map_err(|m| AppError::validation(&m).field("title", &m))?;
    let body = req.body;
    if body.trim().is_empty() {
        return Err(AppError::validation("Document body is required.")
            .field("body", "Document body is required."));
    }
    let now = to_storage_timestamp(SystemClock.now_utc());
    let id = new_id();
    let mut tx = pool.begin().await?;
    investigations::insert_document(
        &mut tx,
        &investigations::NewDocument {
            id: &id,
            patient_id: &req.patient_id,
            encounter_id: req.encounter_id.as_deref(),
            template_id: req.template_id.as_deref(),
            kind: &rules::normalize(&req.kind, 40),
            title: &title,
            body: &body,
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
            action: "documents.create",
            target_type: Some("clinical_document"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!(
                "Created document '{title}' for {} ({}).",
                patient.full_name, patient.patient_number
            ),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(ClinicalDocumentDto {
        id,
        patient_id: req.patient_id,
        patient_name: patient.full_name,
        patient_number: patient.patient_number,
        encounter_id: req.encounter_id,
        kind: rules::normalize(&req.kind, 40),
        title,
        body,
        status: "draft".into(),
        revision: 1,
        created_at: now.clone(),
        updated_at: now,
    })
}

pub async fn finalize_document(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: FinalizeDocumentRequest,
    correlation_id: &str,
) -> Result<(), AppError> {
    let row = investigations::get_document(pool, &req.document_id)
        .await?
        .ok_or_else(|| AppError::not_found("Document not found."))?;
    let status: String = row.get("status");
    if status != "draft" {
        return Err(AppError::conflict("Only draft documents can be finalized."));
    }
    let body: String = row.get("body");
    let title: String = row.get("title");
    let kind: String = row.get("kind");
    let patient_name: String = row.get("patient_name");
    let patient_number: String = row.get("patient_number");
    let snapshot = serde_json::json!({"id":req.document_id,"title":title,"kind":kind,"body":body,"patientName":patient_name,"patientNumber":patient_number,"status":"finalized"}).to_string();
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let affected = investigations::finalize_document(
        &mut tx,
        &req.document_id,
        &body,
        &snapshot,
        &actor.id,
        &now,
    )
    .await?;
    if affected == 0 {
        return Err(AppError::conflict("Document could not be finalized."));
    }
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "documents.finalize",
            target_type: Some("clinical_document"),
            target_id: Some(&req.document_id),
            outcome: "success",
            summary: &format!("Finalized document '{title}'."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn amend_document(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: AmendDocumentRequest,
    correlation_id: &str,
) -> Result<(), AppError> {
    let reason = req.reason.trim();
    if reason.len() < 3 {
        return Err(AppError::validation("Amendment reason is required.")
            .field("reason", "Amendment reason is required."));
    }
    let row = investigations::get_document(pool, &req.document_id)
        .await?
        .ok_or_else(|| AppError::not_found("Document not found."))?;
    let status: String = row.get("status");
    if status != "finalized" && status != "amended" {
        return Err(AppError::conflict(
            "Only finalized documents can be amended.",
        ));
    }
    let title: String = row.get("title");
    let kind: String = row.get("kind");
    let patient_name: String = row.get("patient_name");
    let patient_number: String = row.get("patient_number");
    let body = req.body.trim().to_string();
    if body.is_empty() {
        return Err(AppError::validation("Document body is required.")
            .field("body", "Document body is required."));
    }
    let snapshot = serde_json::json!({"id":req.document_id,"title":title,"kind":kind,"body":body,"patientName":patient_name,"patientNumber":patient_number,"status":"amended","reason":reason}).to_string();
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let affected =
        investigations::amend_document(&mut tx, &req.document_id, &body, reason, &snapshot, &now)
            .await?;
    if affected == 0 {
        return Err(AppError::conflict("Document could not be amended."));
    }
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "documents.amend",
            target_type: Some("clinical_document"),
            target_id: Some(&req.document_id),
            outcome: "success",
            summary: &format!("Amended document '{title}': {reason}"),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn list_referrals(
    pool: &SqlitePool,
    patient_id: Option<String>,
) -> Result<Vec<ReferralDto>, AppError> {
    Ok(investigations::list_referrals(pool, patient_id)
        .await?
        .into_iter()
        .map(|r| ReferralDto {
            id: r.id,
            patient_id: r.patient_id,
            patient_name: r.patient_name,
            patient_number: r.patient_number,
            encounter_id: r.encounter_id,
            referred_to: r.referred_to,
            specialty: r.specialty,
            reason: r.reason,
            urgency: r.urgency,
            summary: r.summary,
            status: r.status,
            created_at: r.created_at,
        })
        .collect())
}
pub async fn create_referral(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: CreateReferralRequest,
    correlation_id: &str,
) -> Result<ReferralDto, AppError> {
    let patient = patients::find_by_id(pool, &req.patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("Patient not found."))?;
    let to = rules::validate_name(&req.referred_to, "Referred-to")
        .map_err(|m| AppError::validation(&m).field("referredTo", &m))?;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let id = new_id();
    let mut tx = pool.begin().await?;
    investigations::insert_referral(
        &mut tx,
        &investigations::NewReferral {
            id: &id,
            patient_id: &req.patient_id,
            encounter_id: req.encounter_id.as_deref(),
            to: &to,
            specialty: &rules::normalize(&req.specialty, 120),
            reason: &rules::normalize(&req.reason, 500),
            urgency: &rules::normalize(&req.urgency, 40),
            summary: &rules::normalize(&req.summary, 2000),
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
            action: "referrals.create",
            target_type: Some("referral"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!("Created referral for {} to {}.", patient.full_name, to),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(ReferralDto {
        id,
        patient_id: req.patient_id,
        patient_name: patient.full_name,
        patient_number: patient.patient_number,
        encounter_id: req.encounter_id,
        referred_to: to,
        specialty: rules::normalize(&req.specialty, 120),
        reason: rules::normalize(&req.reason, 500),
        urgency: rules::normalize(&req.urgency, 40),
        summary: rules::normalize(&req.summary, 2000),
        status: "open".into(),
        created_at: now,
    })
}
pub async fn update_referral_status(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: UpdateReferralStatusRequest,
    correlation_id: &str,
) -> Result<(), AppError> {
    let status = rules::validate_status(&req.status, &["open", "sent", "closed", "cancelled"])
        .map_err(|m| AppError::validation(&m).field("status", &m))?;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    investigations::set_referral_status(&mut tx, &req.referral_id, &status, &now).await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "referrals.status",
            target_type: Some("referral"),
            target_id: Some(&req.referral_id),
            outcome: "success",
            summary: &format!("Referral marked {status}."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

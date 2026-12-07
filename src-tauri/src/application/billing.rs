use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::billing as rules;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_id;
use crate::repositories::{audit, billing, patients};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceDto {
    pub id: String,
    pub name: String,
    pub category: String,
    pub code: String,
    pub default_price_minor: i64,
    pub is_active: bool,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceInput {
    pub id: Option<String>,
    pub name: String,
    pub category: String,
    pub code: String,
    pub default_price_minor: i64,
    pub is_active: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceItemDto {
    pub id: String,
    pub service_id: Option<String>,
    pub description: String,
    pub quantity: i64,
    pub unit_price_minor: i64,
    pub line_total_minor: i64,
    pub sort_order: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceDto {
    pub id: String,
    pub invoice_no: Option<String>,
    pub patient_id: String,
    pub patient_name: String,
    pub patient_number: String,
    pub encounter_id: Option<String>,
    pub status: String,
    pub notes: String,
    pub subtotal_minor: i64,
    pub discount_minor: i64,
    pub total_minor: i64,
    pub paid_minor: i64,
    pub due_minor: i64,
    pub posted_at: Option<String>,
    pub void_reason: String,
    pub created_at: String,
    pub updated_at: String,
    pub items: Vec<InvoiceItemDto>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveInvoiceDraftRequest {
    pub invoice_id: Option<String>,
    pub patient_id: String,
    pub encounter_id: Option<String>,
    pub notes: String,
    pub discount_minor: i64,
    pub items: Vec<rules::InvoiceItemInput>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostInvoiceRequest {
    pub invoice_id: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoidInvoiceDraftRequest {
    pub invoice_id: String,
    pub reason: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentDto {
    pub id: String,
    pub receipt_no: Option<String>,
    pub patient_id: String,
    pub patient_name: String,
    pub patient_number: String,
    pub amount_minor: i64,
    pub method: String,
    pub notes: String,
    pub received_at: String,
    pub status: String,
    pub void_reason: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceivePaymentRequest {
    pub patient_id: String,
    pub amount_minor: i64,
    pub method: String,
    pub notes: String,
    pub invoice_id: Option<String>,
}

fn map_service(r: billing::ServiceRow) -> ServiceDto {
    ServiceDto {
        id: r.id,
        name: r.name,
        category: r.category,
        code: r.code,
        default_price_minor: r.default_price_minor,
        is_active: r.is_active,
    }
}

struct CalcResult {
    subtotal: i64,
    discount: i64,
    total: i64,
    rows: Vec<billing::InvoiceItemRowInput>,
}

fn calc(items: &[rules::InvoiceItemInput], discount_minor: i64) -> Result<CalcResult, AppError> {
    if items.is_empty() {
        return Err(AppError::validation("Add at least one invoice item.")
            .field("items", "Add at least one invoice item."));
    }
    let mut subtotal: i64 = 0;
    let mut rows = Vec::new();
    for (i, it) in items.iter().enumerate() {
        let desc = rules::validate_name(&it.description, "Item description")
            .map_err(|m| AppError::validation(&m).field("items", &m))?;
        let qty = it.quantity;
        if qty <= 0 {
            return Err(AppError::validation("Quantity must be greater than zero.")
                .field("items", "Quantity must be greater than zero."));
        }
        let unit = rules::money_minor(it.unit_price_minor, "Unit price")
            .map_err(|m| AppError::validation(&m).field("items", &m))?;
        let line = qty
            .checked_mul(unit)
            .ok_or_else(|| AppError::validation("Line total is too large."))?;
        subtotal = subtotal
            .checked_add(line)
            .ok_or_else(|| AppError::validation("Invoice total is too large."))?;
        rows.push(billing::InvoiceItemRowInput {
            id: new_id(),
            service_id: it.service_id.clone(),
            description: desc,
            quantity: qty,
            unit_price_minor: unit,
            line_total_minor: line,
            sort_order: i as i64,
        });
    }
    let discount = rules::money_minor(discount_minor, "Discount")
        .map_err(|m| AppError::validation(&m).field("discountMinor", &m))?;
    if discount > subtotal {
        return Err(AppError::validation("Discount cannot exceed subtotal.")
            .field("discountMinor", "Discount cannot exceed subtotal."));
    }
    let total = subtotal - discount;
    Ok(CalcResult {
        subtotal,
        discount,
        total,
        rows,
    })
}

async fn map_invoice(pool: &SqlitePool, row: billing::InvoiceRow) -> Result<InvoiceDto, AppError> {
    let items = billing::list_invoice_items(pool, &row.id)
        .await?
        .into_iter()
        .map(|r| InvoiceItemDto {
            id: r.id,
            service_id: r.service_id,
            description: r.description,
            quantity: r.quantity,
            unit_price_minor: r.unit_price_minor,
            line_total_minor: r.line_total_minor,
            sort_order: r.sort_order,
        })
        .collect();
    Ok(InvoiceDto {
        id: row.id,
        invoice_no: row.invoice_no,
        patient_id: row.patient_id,
        patient_name: row.patient_name,
        patient_number: row.patient_number,
        encounter_id: row.encounter_id,
        status: row.status,
        notes: row.notes,
        subtotal_minor: row.subtotal_minor,
        discount_minor: row.discount_minor,
        total_minor: row.total_minor,
        paid_minor: row.paid_minor,
        due_minor: row.due_minor,
        posted_at: row.posted_at,
        void_reason: row.void_reason,
        created_at: row.created_at,
        updated_at: row.updated_at,
        items,
    })
}

pub async fn list_services(
    pool: &SqlitePool,
    include_inactive: bool,
) -> Result<Vec<ServiceDto>, AppError> {
    Ok(billing::list_services(pool, include_inactive)
        .await?
        .into_iter()
        .map(map_service)
        .collect())
}

pub async fn upsert_service(
    pool: &SqlitePool,
    actor: &SessionUser,
    input: ServiceInput,
    correlation_id: &str,
) -> Result<ServiceDto, AppError> {
    let name = rules::validate_name(&input.name, "Service name")
        .map_err(|m| AppError::validation(&m).field("name", &m))?;
    let price = rules::money_minor(input.default_price_minor, "Price")
        .map_err(|m| AppError::validation(&m).field("defaultPriceMinor", &m))?;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let id = input.id.unwrap_or_else(new_id);
    billing::upsert_service(
        pool,
        &billing::UpsertService {
            id: &id,
            name: &name,
            category: &rules::normalize(&input.category, 40),
            code: &rules::normalize(&input.code, 40),
            price,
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
            action: "billing.service.upsert",
            target_type: Some("service_catalog"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!("Saved service {name}."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(ServiceDto {
        id,
        name,
        category: rules::normalize(&input.category, 40),
        code: rules::normalize(&input.code, 40),
        default_price_minor: price,
        is_active: input.is_active,
    })
}

pub async fn list_invoices(
    pool: &SqlitePool,
    patient_id: Option<String>,
) -> Result<Vec<InvoiceDto>, AppError> {
    let rows = billing::list_invoices(pool, patient_id).await?;
    let mut out = Vec::new();
    for r in rows {
        out.push(map_invoice(pool, r).await?);
    }
    Ok(out)
}

pub async fn save_invoice_draft(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: SaveInvoiceDraftRequest,
    correlation_id: &str,
) -> Result<InvoiceDto, AppError> {
    let patient = patients::find_by_id(pool, &req.patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("Patient not found."))?;
    let calc = calc(&req.items, req.discount_minor)?;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let id = if let Some(existing) = req.invoice_id.clone() {
        let inv = billing::get_invoice(pool, &existing)
            .await?
            .ok_or_else(|| AppError::not_found("Invoice not found."))?;
        if inv.status != "draft" {
            return Err(AppError::conflict("Only draft invoices can be edited."));
        }
        let affected = billing::update_invoice_draft(
            &mut tx,
            &billing::InvoiceDraftUpdate {
                id: &existing,
                notes: &rules::normalize(&req.notes, 1000),
                subtotal: calc.subtotal,
                discount: calc.discount,
                total: calc.total,
                due: calc.total - inv.paid_minor,
                now: &now,
            },
        )
        .await?;
        if affected == 0 {
            return Err(AppError::conflict("Invoice could not be updated."));
        }
        existing
    } else {
        let id = new_id();
        billing::insert_invoice(
            &mut tx,
            &billing::NewInvoice {
                id: &id,
                patient_id: &req.patient_id,
                encounter_id: req.encounter_id.as_deref(),
                notes: &rules::normalize(&req.notes, 1000),
                subtotal: calc.subtotal,
                discount: calc.discount,
                total: calc.total,
                due: calc.total,
                actor: &actor.id,
                now: &now,
            },
        )
        .await?;
        id
    };
    billing::replace_invoice_items(&mut tx, &id, &calc.rows).await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "billing.invoice.save_draft",
            target_type: Some("invoice"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!(
                "Saved invoice draft for {} ({}).",
                patient.full_name, patient.patient_number
            ),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    let row = billing::get_invoice(pool, &id)
        .await?
        .ok_or_else(|| AppError::internal("Failed to load invoice."))?;
    map_invoice(pool, row).await
}

pub async fn post_invoice(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: PostInvoiceRequest,
    correlation_id: &str,
) -> Result<InvoiceDto, AppError> {
    let inv = billing::get_invoice(pool, &req.invoice_id)
        .await?
        .ok_or_else(|| AppError::not_found("Invoice not found."))?;
    if inv.status != "draft" {
        return Err(AppError::conflict("Only draft invoices can be posted."));
    }
    if inv.total_minor < 0 {
        return Err(AppError::validation("Invoice total is invalid."));
    }
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let invoice_no = billing::next_number(&mut tx, "invoices").await?;
    let affected =
        billing::post_invoice(&mut tx, &req.invoice_id, &invoice_no, &actor.id, &now).await?;
    if affected == 0 {
        return Err(AppError::conflict("Invoice could not be posted."));
    }
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "billing.invoice.post",
            target_type: Some("invoice"),
            target_id: Some(&req.invoice_id),
            outcome: "success",
            summary: &format!("Posted invoice {invoice_no}."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    let row = billing::get_invoice(pool, &req.invoice_id)
        .await?
        .ok_or_else(|| AppError::internal("Failed to load invoice."))?;
    map_invoice(pool, row).await
}

pub async fn void_invoice_draft(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: VoidInvoiceDraftRequest,
    correlation_id: &str,
) -> Result<(), AppError> {
    let reason = req.reason.trim();
    if reason.len() < 3 {
        return Err(AppError::validation("Void reason is required.")
            .field("reason", "Void reason is required."));
    }
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let affected = billing::void_invoice(&mut tx, &req.invoice_id, reason, &now).await?;
    if affected == 0 {
        return Err(AppError::conflict("Only draft invoices can be voided."));
    }
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "billing.invoice.void",
            target_type: Some("invoice"),
            target_id: Some(&req.invoice_id),
            outcome: "success",
            summary: &format!("Voided draft invoice: {reason}"),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn list_payments(
    pool: &SqlitePool,
    patient_id: Option<String>,
) -> Result<Vec<PaymentDto>, AppError> {
    Ok(billing::list_payments(pool, patient_id)
        .await?
        .into_iter()
        .map(|r| PaymentDto {
            id: r.id,
            receipt_no: r.receipt_no,
            patient_id: r.patient_id,
            patient_name: r.patient_name,
            patient_number: r.patient_number,
            amount_minor: r.amount_minor,
            method: r.method,
            notes: r.notes,
            received_at: r.received_at,
            status: r.status,
            void_reason: r.void_reason,
        })
        .collect())
}

pub async fn receive_payment(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: ReceivePaymentRequest,
    correlation_id: &str,
) -> Result<PaymentDto, AppError> {
    let patient = patients::find_by_id(pool, &req.patient_id)
        .await?
        .ok_or_else(|| AppError::not_found("Patient not found."))?;
    let amount = rules::money_minor(req.amount_minor, "Payment amount")
        .map_err(|m| AppError::validation(&m).field("amountMinor", &m))?;
    if amount <= 0 {
        return Err(
            AppError::validation("Payment amount must be greater than zero.")
                .field("amountMinor", "Payment amount must be greater than zero."),
        );
    }
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let receipt_no = billing::next_number(&mut tx, "receipts").await?;
    let payment_id = new_id();
    billing::insert_payment(
        &mut tx,
        &billing::NewPayment {
            id: &payment_id,
            receipt_no: &receipt_no,
            patient_id: &req.patient_id,
            amount,
            method: &rules::normalize(&req.method, 40),
            notes: &rules::normalize(&req.notes, 500),
            actor: &actor.id,
            now: &now,
        },
    )
    .await?;

    let mut remaining = amount;
    let targets: Vec<(String, i64)> = if let Some(invoice_id) = req.invoice_id.clone() {
        let inv = billing::get_invoice(pool, &invoice_id)
            .await?
            .ok_or_else(|| AppError::not_found("Invoice not found."))?;
        if inv.patient_id != req.patient_id {
            return Err(
                AppError::validation("Selected invoice belongs to a different patient.").field(
                    "invoiceId",
                    "Selected invoice belongs to a different patient.",
                ),
            );
        }
        if inv.status != "posted" {
            return Err(AppError::conflict(
                "Payments can only be allocated to posted invoices.",
            ));
        }
        vec![(invoice_id, inv.due_minor)]
    } else {
        billing::list_posted_unpaid_invoices(&mut tx, &req.patient_id).await?
    };
    for (invoice_id, due) in targets {
        if remaining <= 0 {
            break;
        }
        let alloc = remaining.min(due);
        if alloc <= 0 {
            continue;
        }
        billing::insert_allocation(&mut tx, &new_id(), &payment_id, &invoice_id, alloc, &now)
            .await?;
        billing::apply_payment_to_invoice(&mut tx, &invoice_id, alloc, &now).await?;
        remaining -= alloc;
    }
    // Remaining amount is recorded as an unapplied patient advance (no fake invoice allocation).
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "billing.payment.receive",
            target_type: Some("payment"),
            target_id: Some(&payment_id),
            outcome: "success",
            summary: &format!(
                "Received payment {receipt_no} for {} ({}) amount {} minor.",
                patient.full_name, patient.patient_number, amount
            ),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(PaymentDto {
        id: payment_id,
        receipt_no: Some(receipt_no),
        patient_id: req.patient_id,
        patient_name: patient.full_name,
        patient_number: patient.patient_number,
        amount_minor: amount,
        method: rules::normalize(&req.method, 40),
        notes: rules::normalize(&req.notes, 500),
        received_at: now,
        status: "posted".into(),
        void_reason: String::new(),
    })
}

pub async fn get_patient_balance(pool: &SqlitePool, patient_id: String) -> Result<i64, AppError> {
    Ok(billing::patient_balance(pool, &patient_id).await?)
}

use sqlx::{Row, SqliteConnection, SqlitePool};

#[derive(Debug, Clone)]
pub struct ServiceRow {
    pub id: String,
    pub name: String,
    pub category: String,
    pub code: String,
    pub default_price_minor: i64,
    pub is_active: bool,
}

pub async fn list_services(
    pool: &SqlitePool,
    include_inactive: bool,
) -> Result<Vec<ServiceRow>, sqlx::Error> {
    let sql = if include_inactive {
        "SELECT * FROM service_catalog ORDER BY name"
    } else {
        "SELECT * FROM service_catalog WHERE is_active=1 ORDER BY name"
    };
    let rows = sqlx::query(sql).fetch_all(pool).await?;
    Ok(rows
        .into_iter()
        .map(|r| ServiceRow {
            id: r.get("id"),
            name: r.get("name"),
            category: r.get("category"),
            code: r.get("code"),
            default_price_minor: r.get("default_price_minor"),
            is_active: r.get::<i64, _>("is_active") != 0,
        })
        .collect())
}

pub struct UpsertService<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub category: &'a str,
    pub code: &'a str,
    pub price: i64,
    pub active: bool,
    pub now: &'a str,
}

pub async fn upsert_service(pool: &SqlitePool, s: &UpsertService<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO service_catalog(id,name,category,code,default_price_minor,is_active,created_at,updated_at) VALUES(?,?,?,?,?,?,?,?)
         ON CONFLICT(id) DO UPDATE SET name=excluded.name,category=excluded.category,code=excluded.code,default_price_minor=excluded.default_price_minor,is_active=excluded.is_active,updated_at=excluded.updated_at",
    )
    .bind(s.id)
    .bind(s.name)
    .bind(s.category)
    .bind(s.code)
    .bind(s.price)
    .bind(if s.active { 1 } else { 0 })
    .bind(s.now)
    .bind(s.now)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Debug, Clone)]
pub struct InvoiceRow {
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
}

#[derive(Debug, Clone)]
pub struct InvoiceItemRow {
    pub id: String,
    pub service_id: Option<String>,
    pub description: String,
    pub quantity: i64,
    pub unit_price_minor: i64,
    pub line_total_minor: i64,
    pub sort_order: i64,
}

fn map_invoice_row(r: sqlx::sqlite::SqliteRow) -> InvoiceRow {
    InvoiceRow {
        id: r.get("id"),
        invoice_no: r.get("invoice_no"),
        patient_id: r.get("patient_id"),
        patient_name: r.get("patient_name"),
        patient_number: r.get("patient_number"),
        encounter_id: r.get("encounter_id"),
        status: r.get("status"),
        notes: r.get("notes"),
        subtotal_minor: r.get("subtotal_minor"),
        discount_minor: r.get("discount_minor"),
        total_minor: r.get("total_minor"),
        paid_minor: r.get("paid_minor"),
        due_minor: r.get("due_minor"),
        posted_at: r.get("posted_at"),
        void_reason: r.get("void_reason"),
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
    }
}

pub async fn list_invoices(
    pool: &SqlitePool,
    patient_id: Option<String>,
) -> Result<Vec<InvoiceRow>, sqlx::Error> {
    let rows = if let Some(pid) = patient_id {
        sqlx::query("SELECT i.*, p.full_name as patient_name, p.patient_number FROM invoices i JOIN patients p ON p.id=i.patient_id WHERE i.patient_id=? ORDER BY i.created_at DESC")
            .bind(pid).fetch_all(pool).await?
    } else {
        sqlx::query("SELECT i.*, p.full_name as patient_name, p.patient_number FROM invoices i JOIN patients p ON p.id=i.patient_id ORDER BY i.created_at DESC LIMIT 200")
            .fetch_all(pool).await?
    };
    Ok(rows.into_iter().map(map_invoice_row).collect())
}

pub async fn list_invoice_items(
    pool: &SqlitePool,
    invoice_id: &str,
) -> Result<Vec<InvoiceItemRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT * FROM invoice_items WHERE invoice_id=? ORDER BY sort_order,id")
        .bind(invoice_id)
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|r| InvoiceItemRow {
            id: r.get("id"),
            service_id: r.get("service_id"),
            description: r.get("description"),
            quantity: r.get("quantity"),
            unit_price_minor: r.get("unit_price_minor"),
            line_total_minor: r.get("line_total_minor"),
            sort_order: r.get("sort_order"),
        })
        .collect())
}

pub struct NewInvoice<'a> {
    pub id: &'a str,
    pub patient_id: &'a str,
    pub encounter_id: Option<&'a str>,
    pub notes: &'a str,
    pub subtotal: i64,
    pub discount: i64,
    pub total: i64,
    pub due: i64,
    pub actor: &'a str,
    pub now: &'a str,
}

pub async fn insert_invoice(
    conn: &mut SqliteConnection,
    inv: &NewInvoice<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO invoices(id,patient_id,encounter_id,status,notes,subtotal_minor,discount_minor,total_minor,paid_minor,due_minor,created_by,created_at,updated_at) VALUES(?,?,?, 'draft',?,?,?,?,0,?,?,?,?)")
        .bind(inv.id).bind(inv.patient_id).bind(inv.encounter_id).bind(inv.notes)
        .bind(inv.subtotal).bind(inv.discount).bind(inv.total).bind(inv.due)
        .bind(inv.actor).bind(inv.now).bind(inv.now)
        .execute(&mut *conn).await?;
    Ok(())
}

#[derive(Debug, Clone)]
pub struct InvoiceItemRowInput {
    pub id: String,
    pub service_id: Option<String>,
    pub description: String,
    pub quantity: i64,
    pub unit_price_minor: i64,
    pub line_total_minor: i64,
    pub sort_order: i64,
}

pub async fn replace_invoice_items(
    conn: &mut SqliteConnection,
    invoice_id: &str,
    items: &[InvoiceItemRowInput],
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM invoice_items WHERE invoice_id=?")
        .bind(invoice_id)
        .execute(&mut *conn)
        .await?;
    for it in items {
        sqlx::query("INSERT INTO invoice_items(id,invoice_id,service_id,description,quantity,unit_price_minor,line_total_minor,sort_order) VALUES(?,?,?,?,?,?,?,?)")
            .bind(&it.id).bind(invoice_id).bind(&it.service_id).bind(&it.description)
            .bind(it.quantity).bind(it.unit_price_minor).bind(it.line_total_minor).bind(it.sort_order)
            .execute(&mut *conn).await?;
    }
    Ok(())
}

pub struct InvoiceDraftUpdate<'a> {
    pub id: &'a str,
    pub notes: &'a str,
    pub subtotal: i64,
    pub discount: i64,
    pub total: i64,
    pub due: i64,
    pub now: &'a str,
}

pub async fn update_invoice_draft(
    conn: &mut SqliteConnection,
    u: &InvoiceDraftUpdate<'_>,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE invoices SET notes=?, subtotal_minor=?, discount_minor=?, total_minor=?, due_minor=?, updated_at=? WHERE id=? AND status='draft'")
        .bind(u.notes).bind(u.subtotal).bind(u.discount).bind(u.total).bind(u.due).bind(u.now).bind(u.id)
        .execute(&mut *conn).await?;
    Ok(r.rows_affected())
}

pub async fn get_invoice(pool: &SqlitePool, id: &str) -> Result<Option<InvoiceRow>, sqlx::Error> {
    let row = sqlx::query("SELECT i.*, p.full_name as patient_name, p.patient_number FROM invoices i JOIN patients p ON p.id=i.patient_id WHERE i.id=?")
        .bind(id).fetch_optional(pool).await?;
    Ok(row.map(map_invoice_row))
}

pub async fn next_number(conn: &mut SqliteConnection, key: &str) -> Result<String, sqlx::Error> {
    let row = sqlx::query("SELECT prefix, next_value FROM number_sequences WHERE key=?")
        .bind(key)
        .fetch_one(&mut *conn)
        .await?;
    let prefix: String = row.get("prefix");
    let next: i64 = row.get("next_value");
    sqlx::query("UPDATE number_sequences SET next_value = next_value + 1 WHERE key=?")
        .bind(key)
        .execute(&mut *conn)
        .await?;
    Ok(format!("{prefix}{next}"))
}

pub async fn post_invoice(
    conn: &mut SqliteConnection,
    id: &str,
    invoice_no: &str,
    actor: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE invoices SET status='posted', invoice_no=?, posted_at=?, posted_by=?, updated_at=? WHERE id=? AND status='draft'")
        .bind(invoice_no).bind(now).bind(actor).bind(now).bind(id)
        .execute(&mut *conn).await?;
    Ok(r.rows_affected())
}

pub async fn void_invoice(
    conn: &mut SqliteConnection,
    id: &str,
    reason: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE invoices SET status='void', void_reason=?, updated_at=? WHERE id=? AND status='draft'")
        .bind(reason).bind(now).bind(id)
        .execute(&mut *conn).await?;
    Ok(r.rows_affected())
}

#[derive(Debug, Clone)]
pub struct PaymentRow {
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

pub async fn list_payments(
    pool: &SqlitePool,
    patient_id: Option<String>,
) -> Result<Vec<PaymentRow>, sqlx::Error> {
    let rows = if let Some(pid) = patient_id {
        sqlx::query("SELECT pay.*, p.full_name as patient_name, p.patient_number FROM payments pay JOIN patients p ON p.id=pay.patient_id WHERE pay.patient_id=? ORDER BY pay.received_at DESC")
            .bind(pid).fetch_all(pool).await?
    } else {
        sqlx::query("SELECT pay.*, p.full_name as patient_name, p.patient_number FROM payments pay JOIN patients p ON p.id=pay.patient_id ORDER BY pay.received_at DESC LIMIT 200")
            .fetch_all(pool).await?
    };
    Ok(rows
        .into_iter()
        .map(|r| PaymentRow {
            id: r.get("id"),
            receipt_no: r.get("receipt_no"),
            patient_id: r.get("patient_id"),
            patient_name: r.get("patient_name"),
            patient_number: r.get("patient_number"),
            amount_minor: r.get("amount_minor"),
            method: r.get("method"),
            notes: r.get("notes"),
            received_at: r.get("received_at"),
            status: r.get("status"),
            void_reason: r.get("void_reason"),
        })
        .collect())
}

pub struct NewPayment<'a> {
    pub id: &'a str,
    pub receipt_no: &'a str,
    pub patient_id: &'a str,
    pub amount: i64,
    pub method: &'a str,
    pub notes: &'a str,
    pub actor: &'a str,
    pub now: &'a str,
}

pub async fn insert_payment(
    conn: &mut SqliteConnection,
    p: &NewPayment<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO payments(id,receipt_no,patient_id,amount_minor,method,notes,received_at,received_by,status,void_reason) VALUES(?,?,?,?,?,?,?,?,'posted','')")
        .bind(p.id).bind(p.receipt_no).bind(p.patient_id).bind(p.amount)
        .bind(p.method).bind(p.notes).bind(p.now).bind(p.actor)
        .execute(&mut *conn).await?;
    Ok(())
}

pub async fn insert_allocation(
    conn: &mut SqliteConnection,
    id: &str,
    payment_id: &str,
    invoice_id: &str,
    amount: i64,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO payment_allocations(id,payment_id,invoice_id,amount_minor,created_at) VALUES(?,?,?,?,?)")
        .bind(id).bind(payment_id).bind(invoice_id).bind(amount).bind(now)
        .execute(&mut *conn).await?;
    Ok(())
}

pub async fn apply_payment_to_invoice(
    conn: &mut SqliteConnection,
    invoice_id: &str,
    amount: i64,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE invoices SET paid_minor = paid_minor + ?, due_minor = CASE WHEN total_minor - (paid_minor + ?) < 0 THEN 0 ELSE total_minor - (paid_minor + ?) END, updated_at=? WHERE id=?")
        .bind(amount).bind(amount).bind(amount).bind(now).bind(invoice_id)
        .execute(&mut *conn).await?;
    Ok(())
}

pub async fn list_posted_unpaid_invoices(
    conn: &mut SqliteConnection,
    patient_id: &str,
) -> Result<Vec<(String, i64)>, sqlx::Error> {
    let rows = sqlx::query("SELECT id, due_minor FROM invoices WHERE patient_id=? AND status='posted' AND due_minor > 0 ORDER BY created_at ASC")
        .bind(patient_id).fetch_all(&mut *conn).await?;
    Ok(rows
        .into_iter()
        .map(|r| (r.get::<String, _>("id"), r.get::<i64, _>("due_minor")))
        .collect())
}

pub async fn patient_balance(pool: &SqlitePool, patient_id: &str) -> Result<i64, sqlx::Error> {
    let row = sqlx::query("SELECT COALESCE(SUM(due_minor),0) as due FROM invoices WHERE patient_id=? AND status='posted'")
        .bind(patient_id).fetch_one(pool).await?;
    Ok(row.get::<i64, _>("due"))
}

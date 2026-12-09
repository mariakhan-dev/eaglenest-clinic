use sqlx::{Row, SqlitePool};

#[derive(Debug, Clone)]
pub struct CountRow {
    pub key: String,
    pub count: i64,
}
#[derive(Debug, Clone)]
pub struct MoneyRow {
    pub count: i64,
    pub total_minor: i64,
    pub _due_minor: i64,
    pub _paid_minor: i64,
}

pub async fn appointment_counts(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<Vec<CountRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT status as key, COUNT(*) as count FROM appointments WHERE service_date >= ? AND service_date <= ? GROUP BY status")
        .bind(from).bind(to).fetch_all(pool).await?;
    Ok(rows
        .into_iter()
        .map(|r| CountRow {
            key: r.get("key"),
            count: r.get("count"),
        })
        .collect())
}

pub async fn new_patients_count(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<i64, sqlx::Error> {
    let row = sqlx::query("SELECT COUNT(*) as c FROM patients WHERE substr(created_at,1,10) >= ? AND substr(created_at,1,10) <= ?")
        .bind(from).bind(to).fetch_one(pool).await?;
    Ok(row.get("c"))
}

pub async fn followups_due_count(
    pool: &SqlitePool,
    on_or_before: &str,
) -> Result<i64, sqlx::Error> {
    let row = sqlx::query(
        "SELECT COUNT(*) as c FROM follow_ups WHERE status IN ('due','missed') AND due_date <= ?",
    )
    .bind(on_or_before)
    .fetch_one(pool)
    .await?;
    Ok(row.get("c"))
}

pub async fn reminders_pending_count(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    let row = sqlx::query(
        "SELECT COUNT(*) as c FROM reminder_jobs WHERE status IN ('pending','prepared')",
    )
    .fetch_one(pool)
    .await?;
    Ok(row.get("c"))
}

pub async fn invoice_money(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<MoneyRow, sqlx::Error> {
    let row = sqlx::query("SELECT COUNT(*) as count, COALESCE(SUM(total_minor),0) as total_minor, COALESCE(SUM(due_minor),0) as due_minor, COALESCE(SUM(paid_minor),0) as paid_minor FROM invoices WHERE status='posted' AND substr(COALESCE(posted_at, created_at),1,10) >= ? AND substr(COALESCE(posted_at, created_at),1,10) <= ?")
        .bind(from).bind(to).fetch_one(pool).await?;
    Ok(MoneyRow {
        count: row.get("count"),
        total_minor: row.get("total_minor"),
        _due_minor: row.get("due_minor"),
        _paid_minor: row.get("paid_minor"),
    })
}

pub async fn outstanding_due_total(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    let row = sqlx::query("SELECT COALESCE(SUM(due_minor),0) as c FROM invoices WHERE status='posted' AND due_minor > 0").fetch_one(pool).await?;
    Ok(row.get("c"))
}

pub async fn payments_collected(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<(i64, i64), sqlx::Error> {
    let row = sqlx::query("SELECT COUNT(*) as count, COALESCE(SUM(amount_minor),0) as total FROM payments WHERE status='posted' AND substr(received_at,1,10) >= ? AND substr(received_at,1,10) <= ?")
        .bind(from).bind(to).fetch_one(pool).await?;
    Ok((row.get("count"), row.get("total")))
}

pub async fn expenses_posted(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<(i64, i64), sqlx::Error> {
    let row = sqlx::query("SELECT COUNT(*) as count, COALESCE(SUM(amount_minor),0) as total FROM expenses WHERE status='posted' AND substr(paid_at,1,10) >= ? AND substr(paid_at,1,10) <= ?")
        .bind(from).bind(to).fetch_one(pool).await?;
    Ok((row.get("count"), row.get("total")))
}

#[derive(Debug, Clone)]
pub struct DetailRow {
    pub id: String,
    pub date: String,
    pub kind: String,
    pub reference: String,
    pub patient: String,
    pub description: String,
    pub amount_minor: i64,
    pub status: String,
}

pub async fn invoice_rows(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<Vec<DetailRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT i.id, substr(COALESCE(i.posted_at,i.created_at),1,10) as date, COALESCE(i.invoice_no,i.id) as reference, p.full_name || ' (' || p.patient_number || ')' as patient, i.notes as description, i.total_minor as amount_minor, i.status FROM invoices i JOIN patients p ON p.id=i.patient_id WHERE substr(COALESCE(i.posted_at,i.created_at),1,10) >= ? AND substr(COALESCE(i.posted_at,i.created_at),1,10) <= ? ORDER BY date DESC, i.created_at DESC LIMIT 200")
        .bind(from).bind(to).fetch_all(pool).await?;
    Ok(rows
        .into_iter()
        .map(|r| DetailRow {
            id: r.get("id"),
            date: r.get("date"),
            kind: "invoice".into(),
            reference: r.get("reference"),
            patient: r.get("patient"),
            description: r.get("description"),
            amount_minor: r.get("amount_minor"),
            status: r.get("status"),
        })
        .collect())
}
pub async fn payment_rows(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<Vec<DetailRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT pay.id, substr(pay.received_at,1,10) as date, COALESCE(pay.receipt_no,pay.id) as reference, p.full_name || ' (' || p.patient_number || ')' as patient, pay.method || CASE WHEN pay.notes='' THEN '' ELSE ' - ' || pay.notes END as description, pay.amount_minor as amount_minor, pay.status FROM payments pay JOIN patients p ON p.id=pay.patient_id WHERE substr(pay.received_at,1,10) >= ? AND substr(pay.received_at,1,10) <= ? ORDER BY pay.received_at DESC LIMIT 200")
        .bind(from).bind(to).fetch_all(pool).await?;
    Ok(rows
        .into_iter()
        .map(|r| DetailRow {
            id: r.get("id"),
            date: r.get("date"),
            kind: "payment".into(),
            reference: r.get("reference"),
            patient: r.get("patient"),
            description: r.get("description"),
            amount_minor: r.get("amount_minor"),
            status: r.get("status"),
        })
        .collect())
}
pub async fn expense_rows(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<Vec<DetailRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT e.id, substr(e.paid_at,1,10) as date, c.name as reference, COALESCE(e.payee,'') as patient, e.notes as description, e.amount_minor as amount_minor, e.status FROM expenses e JOIN expense_categories c ON c.id=e.category_id WHERE substr(e.paid_at,1,10) >= ? AND substr(e.paid_at,1,10) <= ? ORDER BY e.paid_at DESC LIMIT 200")
        .bind(from).bind(to).fetch_all(pool).await?;
    Ok(rows
        .into_iter()
        .map(|r| DetailRow {
            id: r.get("id"),
            date: r.get("date"),
            kind: "expense".into(),
            reference: r.get("reference"),
            patient: r.get("patient"),
            description: r.get("description"),
            amount_minor: r.get("amount_minor"),
            status: r.get("status"),
        })
        .collect())
}
pub async fn appointment_rows(
    pool: &SqlitePool,
    from: &str,
    to: &str,
) -> Result<Vec<DetailRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT a.id, a.service_date as date, a.start_time as reference, p.full_name || ' (' || p.patient_number || ')' as patient, COALESCE(u.display_name,'') || CASE WHEN a.reason='' THEN '' ELSE ' - ' || a.reason END as description, 0 as amount_minor, a.status FROM appointments a JOIN patients p ON p.id=a.patient_id LEFT JOIN users u ON u.id=a.doctor_id WHERE a.service_date >= ? AND a.service_date <= ? ORDER BY a.service_date DESC, a.start_time DESC LIMIT 200")
        .bind(from).bind(to).fetch_all(pool).await?;
    Ok(rows
        .into_iter()
        .map(|r| DetailRow {
            id: r.get("id"),
            date: r.get("date"),
            kind: "appointment".into(),
            reference: r.get("reference"),
            patient: r.get("patient"),
            description: r.get("description"),
            amount_minor: r.get("amount_minor"),
            status: r.get("status"),
        })
        .collect())
}

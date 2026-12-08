use sqlx::{Row, SqliteConnection, SqlitePool};

#[derive(Debug, Clone)]
pub struct CategoryRow {
    pub id: String,
    pub name: String,
    pub is_active: bool,
}
#[derive(Debug, Clone)]
pub struct ExpenseRow {
    pub id: String,
    pub category_id: String,
    pub category_name: String,
    pub amount_minor: i64,
    pub paid_at: String,
    pub method: String,
    pub payee: String,
    pub reference: String,
    pub notes: String,
    pub status: String,
    pub void_reason: String,
}
#[derive(Debug, Clone)]
pub struct CashSessionRow {
    pub id: String,
    pub opened_at: String,
    pub opening_minor: i64,
    pub status: String,
    pub closed_at: Option<String>,
    pub counted_minor: Option<i64>,
    pub expected_minor: Option<i64>,
    pub variance_minor: Option<i64>,
    pub notes: String,
    pub close_reason: String,
}

pub async fn list_categories(
    pool: &SqlitePool,
    include_inactive: bool,
) -> Result<Vec<CategoryRow>, sqlx::Error> {
    let sql = if include_inactive {
        "SELECT id,name,is_active FROM expense_categories ORDER BY name"
    } else {
        "SELECT id,name,is_active FROM expense_categories WHERE is_active=1 ORDER BY name"
    };
    let rows = sqlx::query(sql).fetch_all(pool).await?;
    Ok(rows
        .into_iter()
        .map(|r| CategoryRow {
            id: r.get("id"),
            name: r.get("name"),
            is_active: r.get::<i64, _>("is_active") != 0,
        })
        .collect())
}
pub async fn upsert_category(
    pool: &SqlitePool,
    id: &str,
    name: &str,
    is_active: bool,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO expense_categories(id,name,is_active,created_at,updated_at) VALUES(?,?,?,?,?)
      ON CONFLICT(id) DO UPDATE SET name=excluded.name,is_active=excluded.is_active,updated_at=excluded.updated_at")
      .bind(id).bind(name).bind(if is_active{1}else{0}).bind(now).bind(now).execute(pool).await?;
    Ok(())
}
pub async fn category_exists(pool: &SqlitePool, id: &str) -> Result<bool, sqlx::Error> {
    let r = sqlx::query("SELECT 1 as one FROM expense_categories WHERE id=?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(r.is_some())
}

pub async fn list_expenses(pool: &SqlitePool) -> Result<Vec<ExpenseRow>, sqlx::Error> {
    let rows = sqlx::query("SELECT e.id,e.category_id,c.name as category_name,e.amount_minor,e.paid_at,e.method,e.payee,e.reference,e.notes,e.status,e.void_reason FROM expenses e JOIN expense_categories c ON c.id=e.category_id ORDER BY e.paid_at DESC, e.created_at DESC LIMIT 200").fetch_all(pool).await?;
    Ok(rows
        .into_iter()
        .map(|r| ExpenseRow {
            id: r.get("id"),
            category_id: r.get("category_id"),
            category_name: r.get("category_name"),
            amount_minor: r.get("amount_minor"),
            paid_at: r.get("paid_at"),
            method: r.get("method"),
            payee: r.get("payee"),
            reference: r.get("reference"),
            notes: r.get("notes"),
            status: r.get("status"),
            void_reason: r.get("void_reason"),
        })
        .collect())
}
pub struct NewExpense<'a> {
    pub id: &'a str,
    pub category_id: &'a str,
    pub amount_minor: i64,
    pub paid_at: &'a str,
    pub method: &'a str,
    pub payee: &'a str,
    pub reference: &'a str,
    pub notes: &'a str,
    pub actor: &'a str,
    pub now: &'a str,
}
pub async fn insert_expense(
    conn: &mut SqliteConnection,
    e: &NewExpense<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO expenses(id,category_id,amount_minor,paid_at,method,payee,reference,notes,status,void_reason,created_by,created_at,updated_at) VALUES(?,?,?,?,?,?,?,?, 'posted','',?,?,?)")
      .bind(e.id).bind(e.category_id).bind(e.amount_minor).bind(e.paid_at).bind(e.method).bind(e.payee).bind(e.reference).bind(e.notes).bind(e.actor).bind(e.now).bind(e.now).execute(&mut *conn).await?;
    Ok(())
}
pub async fn void_expense(
    conn: &mut SqliteConnection,
    id: &str,
    reason: &str,
    now: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE expenses SET status='void', void_reason=?, updated_at=? WHERE id=? AND status='posted'").bind(reason).bind(now).bind(id).execute(&mut *conn).await?;
    Ok(r.rows_affected())
}

pub async fn get_open_session(pool: &SqlitePool) -> Result<Option<CashSessionRow>, sqlx::Error> {
    let row = sqlx::query("SELECT id,opened_at,opening_minor,status,closed_at,counted_minor,expected_minor,variance_minor,notes,close_reason FROM cash_sessions WHERE status='open' ORDER BY opened_at DESC LIMIT 1").fetch_optional(pool).await?;
    Ok(row.map(|r| CashSessionRow {
        id: r.get("id"),
        opened_at: r.get("opened_at"),
        opening_minor: r.get("opening_minor"),
        status: r.get("status"),
        closed_at: r.get("closed_at"),
        counted_minor: r.get("counted_minor"),
        expected_minor: r.get("expected_minor"),
        variance_minor: r.get("variance_minor"),
        notes: r.get("notes"),
        close_reason: r.get("close_reason"),
    }))
}
pub async fn insert_session(
    conn: &mut SqliteConnection,
    id: &str,
    actor: &str,
    now: &str,
    opening: i64,
    notes: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO cash_sessions(id,opened_by,opened_at,opening_minor,status,notes) VALUES(?,?,?,?,'open',?)")
      .bind(id).bind(actor).bind(now).bind(opening).bind(notes).execute(&mut *conn).await?;
    Ok(())
}
pub struct CloseSession<'a> {
    pub id: &'a str,
    pub actor: &'a str,
    pub now: &'a str,
    pub counted: i64,
    pub expected: i64,
    pub variance: i64,
    pub reason: &'a str,
}
pub async fn close_session(
    conn: &mut SqliteConnection,
    c: &CloseSession<'_>,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE cash_sessions SET status='closed', closed_by=?, closed_at=?, counted_minor=?, expected_minor=?, variance_minor=?, close_reason=? WHERE id=? AND status='open'")
      .bind(c.actor).bind(c.now).bind(c.counted).bind(c.expected).bind(c.variance).bind(c.reason).bind(c.id).execute(&mut *conn).await?;
    Ok(r.rows_affected())
}
pub async fn sum_posted_cash_payments(pool: &SqlitePool, since: &str) -> Result<i64, sqlx::Error> {
    let row = sqlx::query("SELECT COALESCE(SUM(amount_minor),0) as total FROM payments WHERE status='posted' AND method='cash' AND received_at >= ?").bind(since).fetch_one(pool).await?;
    Ok(row.get("total"))
}
pub async fn sum_posted_cash_expenses(pool: &SqlitePool, since: &str) -> Result<i64, sqlx::Error> {
    let row = sqlx::query("SELECT COALESCE(SUM(amount_minor),0) as total FROM expenses WHERE status='posted' AND method='cash' AND paid_at >= ?").bind(since).fetch_one(pool).await?;
    Ok(row.get("total"))
}

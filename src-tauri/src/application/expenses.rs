use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::expenses as rules;
use crate::domain::ids::new_id;
use crate::repositories::{audit, expenses};
use sqlx::{Row, SqlitePool};

fn cat(r: expenses::CategoryRow) -> rules::ExpenseCategoryDto {
    rules::ExpenseCategoryDto {
        id: r.id,
        name: r.name,
        is_active: r.is_active,
    }
}
fn exp(r: expenses::ExpenseRow) -> rules::ExpenseDto {
    rules::ExpenseDto {
        id: r.id,
        category_id: r.category_id,
        category_name: r.category_name,
        amount_minor: r.amount_minor,
        paid_at: r.paid_at,
        method: r.method,
        payee: r.payee,
        reference: r.reference,
        notes: r.notes,
        status: r.status,
        void_reason: r.void_reason,
    }
}
fn sess(r: expenses::CashSessionRow) -> rules::CashSessionDto {
    rules::CashSessionDto {
        id: r.id,
        opened_at: r.opened_at,
        opening_minor: r.opening_minor,
        status: r.status,
        closed_at: r.closed_at,
        counted_minor: r.counted_minor,
        expected_minor: r.expected_minor,
        variance_minor: r.variance_minor,
        notes: r.notes,
        close_reason: r.close_reason,
    }
}

pub async fn list_categories(
    pool: &SqlitePool,
    include_inactive: bool,
) -> Result<Vec<rules::ExpenseCategoryDto>, AppError> {
    Ok(expenses::list_categories(pool, include_inactive)
        .await?
        .into_iter()
        .map(cat)
        .collect())
}
pub async fn upsert_category(
    pool: &SqlitePool,
    actor: &SessionUser,
    input: rules::ExpenseCategoryInput,
    correlation_id: &str,
) -> Result<rules::ExpenseCategoryDto, AppError> {
    let name = rules::name(&input.name, "Category name")
        .map_err(|m| AppError::validation(&m).field("name", &m))?;
    let id = input.id.unwrap_or_else(new_id);
    let now = to_storage_timestamp(SystemClock.now_utc());
    expenses::upsert_category(pool, &id, &name, input.is_active, &now).await?;
    let mut tx = pool.begin().await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "expenses.category.upsert",
            target_type: Some("expense_category"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!("Saved expense category {name}."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(rules::ExpenseCategoryDto {
        id,
        name,
        is_active: input.is_active,
    })
}

pub async fn list_expenses(pool: &SqlitePool) -> Result<Vec<rules::ExpenseDto>, AppError> {
    Ok(expenses::list_expenses(pool)
        .await?
        .into_iter()
        .map(exp)
        .collect())
}

pub async fn create_expense(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: rules::CreateExpenseRequest,
    correlation_id: &str,
) -> Result<rules::ExpenseDto, AppError> {
    if !expenses::category_exists(pool, &req.category_id).await? {
        return Err(AppError::not_found("Expense category not found.")
            .field("categoryId", "Expense category not found."));
    }
    let amount = rules::money(req.amount_minor, "Amount", false)
        .map_err(|m| AppError::validation(&m).field("amountMinor", &m))?;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let paid_at = if req.paid_at.trim().is_empty() {
        now.clone()
    } else {
        req.paid_at.trim().to_string()
    };
    let id = new_id();
    let mut tx = pool.begin().await?;
    expenses::insert_expense(
        &mut tx,
        &expenses::NewExpense {
            id: &id,
            category_id: &req.category_id,
            amount_minor: amount,
            paid_at: &paid_at,
            method: &rules::normalize(&req.method, 40),
            payee: &rules::normalize(&req.payee, 120),
            reference: &rules::normalize(&req.reference, 80),
            notes: &rules::normalize(&req.notes, 500),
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
            action: "expenses.expense.create",
            target_type: Some("expense"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!("Posted expense {} minor.", amount),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    let row = expenses::list_expenses(pool)
        .await?
        .into_iter()
        .find(|r| r.id == id)
        .ok_or_else(|| AppError::internal("Failed to load expense."))?;
    Ok(exp(row))
}

pub async fn void_expense(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: rules::VoidExpenseRequest,
    correlation_id: &str,
) -> Result<(), AppError> {
    let reason = req.reason.trim();
    if reason.len() < 3 {
        return Err(AppError::validation("Void reason is required.")
            .field("reason", "Void reason is required."));
    }
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let affected = expenses::void_expense(&mut tx, &req.expense_id, reason, &now).await?;
    if affected == 0 {
        return Err(AppError::conflict("Only posted expenses can be voided."));
    }
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "expenses.expense.void",
            target_type: Some("expense"),
            target_id: Some(&req.expense_id),
            outcome: "success",
            summary: &format!("Voided expense: {reason}"),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn open_cash_session(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: rules::OpenCashSessionRequest,
    correlation_id: &str,
) -> Result<rules::CashSessionDto, AppError> {
    let opening = rules::money(req.opening_minor, "Opening amount", true)
        .map_err(|m| AppError::validation(&m).field("openingMinor", &m))?;
    if expenses::get_open_session(pool).await?.is_some() {
        return Err(AppError::conflict("A cash session is already open."));
    }
    let now = to_storage_timestamp(SystemClock.now_utc());
    let id = new_id();
    let mut tx = pool.begin().await?;
    expenses::insert_session(
        &mut tx,
        &id,
        &actor.id,
        &now,
        opening,
        &rules::normalize(&req.notes, 500),
    )
    .await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "cash.session.open",
            target_type: Some("cash_session"),
            target_id: Some(&id),
            outcome: "success",
            summary: &format!("Opened cash session with opening {opening} minor."),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(sess(expenses::get_open_session(pool).await?.ok_or_else(
        || AppError::internal("Failed to load cash session."),
    )?))
}

pub async fn get_cash_summary(pool: &SqlitePool) -> Result<rules::CashSummaryDto, AppError> {
    let open = expenses::get_open_session(pool).await?.map(sess);
    let (payments, expense_total, opening, since) = if let Some(ref s) = open {
        (
            expenses::sum_posted_cash_payments(pool, &s.opened_at).await?,
            expenses::sum_posted_cash_expenses(pool, &s.opened_at).await?,
            s.opening_minor,
            s.opened_at.clone(),
        )
    } else {
        (0, 0, 0, String::new())
    };
    let _ = since;
    Ok(rules::CashSummaryDto {
        open_session: open,
        posted_payments_minor: payments,
        posted_expenses_minor: expense_total,
        expected_cash_minor: opening + payments - expense_total,
    })
}

pub async fn close_cash_session(
    pool: &SqlitePool,
    actor: &SessionUser,
    req: rules::CloseCashSessionRequest,
    correlation_id: &str,
) -> Result<rules::CashSessionDto, AppError> {
    let counted = rules::money(req.counted_minor, "Counted amount", true)
        .map_err(|m| AppError::validation(&m).field("countedMinor", &m))?;
    let reason = req.close_reason.trim();
    if reason.len() < 3 {
        return Err(AppError::validation("Close reason is required.")
            .field("closeReason", "Close reason is required."));
    }
    let open = expenses::get_open_session(pool)
        .await?
        .ok_or_else(|| AppError::conflict("No open cash session."))?;
    if open.id != req.session_id {
        return Err(AppError::conflict(
            "Cash session does not match the open session.",
        ));
    }
    let payments = expenses::sum_posted_cash_payments(pool, &open.opened_at).await?;
    let expense_total = expenses::sum_posted_cash_expenses(pool, &open.opened_at).await?;
    let expected = open.opening_minor + payments - expense_total;
    let variance = counted - expected;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    let affected = expenses::close_session(
        &mut tx,
        &expenses::CloseSession {
            id: &open.id,
            actor: &actor.id,
            now: &now,
            counted,
            expected,
            variance,
            reason,
        },
    )
    .await?;
    if affected == 0 {
        return Err(AppError::conflict("Cash session could not be closed."));
    }
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "cash.session.close",
            target_type: Some("cash_session"),
            target_id: Some(&open.id),
            outcome: "success",
            summary: &format!(
                "Closed cash session. expected={expected} counted={counted} variance={variance}."
            ),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    let row = sqlx::query("SELECT id,opened_at,opening_minor,status,closed_at,counted_minor,expected_minor,variance_minor,notes,close_reason FROM cash_sessions WHERE id=?").bind(&open.id).fetch_one(pool).await?;
    Ok(sess(expenses::CashSessionRow {
        id: row.get("id"),
        opened_at: row.get("opened_at"),
        opening_minor: row.get("opening_minor"),
        status: row.get("status"),
        closed_at: row.get("closed_at"),
        counted_minor: row.get("counted_minor"),
        expected_minor: row.get("expected_minor"),
        variance_minor: row.get("variance_minor"),
        notes: row.get("notes"),
        close_reason: row.get("close_reason"),
    }))
}

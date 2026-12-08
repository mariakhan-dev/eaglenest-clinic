use serde::{Deserialize, Serialize};

pub fn normalize(s: &str, max: usize) -> String {
    s.trim().chars().take(max).collect()
}
pub fn name(v: &str, label: &str) -> Result<String, String> {
    let t = v.trim();
    if t.is_empty() {
        return Err(format!("{} is required.", label));
    }
    if t.chars().count() > 120 {
        return Err(format!("{} is too long.", label));
    }
    Ok(t.to_string())
}
pub fn money(v: i64, label: &str, allow_zero: bool) -> Result<i64, String> {
    if v < 0 || (!allow_zero && v == 0) {
        return Err(format!(
            "{} must be {} than zero.",
            label,
            if allow_zero {
                "zero or greater"
            } else {
                "greater"
            }
        ));
    }
    Ok(v)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseCategoryDto {
    pub id: String,
    pub name: String,
    pub is_active: bool,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseCategoryInput {
    pub id: Option<String>,
    pub name: String,
    pub is_active: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseDto {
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
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateExpenseRequest {
    pub category_id: String,
    pub amount_minor: i64,
    pub paid_at: String,
    pub method: String,
    pub payee: String,
    pub reference: String,
    pub notes: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoidExpenseRequest {
    pub expense_id: String,
    pub reason: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CashSessionDto {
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
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenCashSessionRequest {
    pub opening_minor: i64,
    pub notes: String,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloseCashSessionRequest {
    pub session_id: String,
    pub counted_minor: i64,
    pub close_reason: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CashSummaryDto {
    pub open_session: Option<CashSessionDto>,
    pub posted_payments_minor: i64,
    pub posted_expenses_minor: i64,
    pub expected_cash_minor: i64,
}

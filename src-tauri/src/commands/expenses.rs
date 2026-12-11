use crate::application::expenses;
use crate::commands::error::CommandError;
use crate::commands::guard;
use crate::domain::expenses as dto;
use crate::domain::ids::new_correlation_id;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_expense_categories(
    state: State<'_, AppState>,
    include_inactive: Option<bool>,
) -> Result<Vec<dto::ExpenseCategoryDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("expenses.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    expenses::list_categories(pool, include_inactive.unwrap_or(false))
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn upsert_expense_category(
    state: State<'_, AppState>,
    input: dto::ExpenseCategoryInput,
) -> Result<dto::ExpenseCategoryDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("expenses.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    expenses::upsert_category(pool, &actor, input, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn list_expenses(
    state: State<'_, AppState>,
) -> Result<Vec<dto::ExpenseDto>, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("expenses.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    expenses::list_expenses(pool)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn create_expense(
    state: State<'_, AppState>,
    request: dto::CreateExpenseRequest,
) -> Result<dto::ExpenseDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("expenses.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    expenses::create_expense(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn void_expense(
    state: State<'_, AppState>,
    request: dto::VoidExpenseRequest,
) -> Result<(), CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("expenses.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    crate::application::license::require_writable(pool, state.app_version())
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id.clone(), state.logger()))?;
    expenses::void_expense(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn open_cash_session(
    state: State<'_, AppState>,
    request: dto::OpenCashSessionRequest,
) -> Result<dto::CashSessionDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("cash.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    expenses::open_cash_session(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn get_cash_summary(
    state: State<'_, AppState>,
) -> Result<dto::CashSummaryDto, CommandError> {
    let correlation_id = new_correlation_id();
    guard::require(&state, Some("cash.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    expenses::get_cash_summary(pool)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}
#[tauri::command]
pub async fn close_cash_session(
    state: State<'_, AppState>,
    request: dto::CloseCashSessionRequest,
) -> Result<dto::CashSessionDto, CommandError> {
    let correlation_id = new_correlation_id();
    let actor = guard::require(&state, Some("cash.manage"), &correlation_id)?;
    let pool = guard::pool(&state, &correlation_id)?;
    expenses::close_cash_session(pool, &actor, request, &correlation_id)
        .await
        .map_err(|e| CommandError::from_app(e, correlation_id, state.logger()))
}

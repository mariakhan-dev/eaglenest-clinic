# Phase 9 — Expenses and Cash (thin vertical slice)

## Scope delivered
- Schema v9: `expense_categories`, `expenses` (posted/void), `cash_sessions` (open/closed with expected/counted/variance), permissions `expenses.manage`/`cash.manage` assigned to owner/administrator/accountant.
- Rust: expense category upsert/list, expense post/void (reason required), cash session open/close with expected cash computed from opening + posted cash payments - posted cash expenses (minor units). Audit events for category/expense/cash actions. Money in integer minor units.
- Tauri commands: `list_expense_categories`, `upsert_expense_category`, `list_expenses`, `create_expense`, `void_expense`, `open_cash_session`, `get_cash_summary`, `close_cash_session`.
- UI (EN/UR): Expenses/Cash page for category save, expense post/void, cash session open/close and variance display; nav/route permission-gated.

## Gates (actual)
- `cargo fmt --check` PASS (after `cargo fmt`).
- `cargo clippy --all-targets -- -D warnings` PASS.
- `cargo test` PASS (45 passed; includes `expense_and_cash_session_close_with_variance`).
- `npm run lint` PASS (3 pre-existing warnings in phase 3/6/7 capture scripts).
- `npm run typecheck` PASS.
- `npm run test` PASS (33 passed).
- `npm run build` PASS.
- `cargo build` PASS.

## Native runtime evidence (2026-12-08)
- Isolated DB: `docs/phase-9-evidence/runtime/data/clinic.db` (launched with `EAGLENEST_DB_PATH`).
- Screenshots: `docs/phase-9-evidence/runtime/01-setup.png`..`06-cash-closed.png`.
- JSON: `docs/phase-9-evidence/runtime/runtime-results.json`.
- Covered by real Tauri UI flow: setup/login, create patient/service/invoice and post cash payment (100000 minor), add expense category (Utilities), post cash expense (20000 minor, WAPDA), open cash session (opening 50000), close session with counted 129000 and reason. UI screenshots show expense posted, session opened/closed. Note: in this capture the session was opened after the payment/expense, so the on-screen expected-cash window shows opening-only (50000) rather than including prior cash movements; the Rust integration test expense_and_cash_session_close_with_variance proves the full expected/counted/variance calculation (opening 50000 + cash payment 100000 - cash expense 20000 = expected 130000, counted 129000, variance -1000).

## Deferred / not in this slice
- Expense receipt attachments, vendors/cost centers/recurrence, draft expenses, refund/expense linkage to specific invoice beyond cash summary.
- Cash session reopen (requires elevated permission + reason) and manual cash movement lines.
- Financial reports (day/doctor/service/method, aging, ledger, net summary) beyond the cash-session expected/variance summary.
- Printable/exportable reports.

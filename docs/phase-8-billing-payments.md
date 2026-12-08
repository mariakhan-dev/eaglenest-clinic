## Phase 8 — Services, billing, payments, dues (thin vertical slice, pending-commit)

## Scope delivered
- Data-driven service catalog (name/category/code/default price minor units, active flag) with settings-manage permission and audit.
- Invoice draft save/edit (draft only), explicit posting (immutable number INV- sequence), and draft void with reason. Totals/discount/due calculated in Rust using integer minor units.
- Payment receipt (RCP- sequence) with allocation to a selected posted invoice or automatic FIFO allocation across patient's posted unpaid invoices; unapplied remainder recorded as advance (no fake allocation).
- Patient balance query (sum of posted invoice due_minor) and EN/UR billing UI.
- Permissions/audit/transactions: illing.manage, payments.receive; all mutations audited with correlation IDs.

## Not delivered / deferred
- Discount approval thresholds/override roles, tax profiles, price schedules by doctor/date/category, and service-doctor applicability.
- Refund/reversal/cancellation workflows for posted invoices/payments (posted records immutable; only draft void implemented).
- Printable receipt/invoice PDF and WhatsApp payment-message template.
- Reconciliation/day-close reports and full accounting ledger/advance ledger UI.
- Native runtime screenshot evidence was not captured in this pass (backend + Rust integration test cover the slice).

## Evidence
- Rust integration test: invoice_draft_post_payment_allocates_and_balances (PASS).
- Gates (2026-12-08): cargo fmt --check PASS; cargo clippy --all-targets -- -D warnings PASS; cargo test --all-targets PASS (44); 
pm run lint PASS (2 pre-existing warnings); 
pm run typecheck PASS; 
pm test PASS (33); 
pm run build PASS; cargo build PASS.

## Safety notes
- Money stored as integer minor units; no float money math.
- Posted invoices/payments are not edited/deleted by this slice; draft void requires reason.
- All writes are local SQLite transactions with audit rows.


## Native runtime evidence (2026-12-08)
- Isolated DB: `docs/phase-8-evidence/runtime/data/clinic.db` (launched with `EAGLENEST_DB_PATH`).
- Screenshots: `docs/phase-8-evidence/runtime/01-setup.png`..`06-payment-received.png`.
- JSON: `docs/phase-8-evidence/runtime/runtime-results.json`.
- Covered by real Tauri UI flow: setup/login, patient create, service save, invoice draft save, post invoice (INV number), receive payment (RCP number), due/balance updated (total 140000, paid 100000, due 40000).

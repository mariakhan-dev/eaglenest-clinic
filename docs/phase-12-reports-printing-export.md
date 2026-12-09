# Phase 12 - Reports, Printing System, Exports (Thin Vertical Slice)

Date: 2026-12-09
Status: Complete (thin slice; local evidence captured)
Branch: master

## Scope delivered

- Real local Reports screen (EN/UR) with:
  - date range filter (from/to)
  - operational KPIs (appointments/completed/cancelled+no-show/new patients/follow-ups due/reminders pending)
  - finance KPIs (permission-gated): posted invoices/invoiced, collected, posted expenses, operational net, outstanding dues
  - drill-down rows by kind: appointments / invoices / payments / expenses
  - clear basis label: operational net = posted collections minus posted expenses in selected range; outstanding dues = all posted unpaid invoices (not range-limited); not accounting profit.
- CSV export (real local data) with:
  - spreadsheet-formula escaping for leading = + - @ (and CSV quoting/escaping)
  - metadata rows: clinic, report kind, from/to, timezone, generated-at, generated-by
  - audit record per export (reports.export)
  - permission gate (reports.export)
- Print hardening:
  - DB-backed print settings (print.invoice.*, print.receipt.*) with Settings UI (paper/margin/footer)
  - report print preview window uses configured invoice paper/margin
  - Billing: printable invoice (posted/void) and payment receipt using clinic identity + print settings
  - prescription print flow kept consistent (no redesign)
- Migration 0011_reports_print.sql adds report permissions/role mappings and print settings; schema bumped to 11.

## Non-goals / constraints preserved

- No automatic WhatsApp/send path (manual-only remains).
- No cloud dependency; all reports/exports from local SQLite.
- Money remains integer minor units (PKR paisa) in Rust/domain; UI formats PKR.
- Posted/finalized records remain immutable; reports read posted records.
- No optional Phase 11 inventory work.

## Permission model (Phase 12 slice)

- reports.view: view operational report summary/rows.
- reports.finance: view finance KPIs and finance rows (invoices/payments/expenses); also satisfies report-view guard.
- reports.export: export CSV (audited). Owner bypass applies via existing guard model.
- Print settings read allowed for settings.manage, reports.view, reports.finance, billing.manage (needed for printing). Print settings update requires settings.manage.

## Automated/runtime evidence (isolated DB)

Evidence folder: docs/phase-12-evidence/runtime/

- 05-reports-summary.png - Reports screen with filters, operational + finance summary, basis text.
- 06-reports-payments.png, 07-reports-expenses.png, 08-reports-invoices.png - drill-down kind selection (expenses row visible).
- 09-settings-print.png - Print settings UI (invoice/receipt paper, margin, footer).
- eaglenest-payments-2026-11-09-to-2026-12-09.csv - exported CSV with metadata rows (clinic/range/timezone/generated-at/by) and header row.
- eaglenest-appointments-2026-11-09-to-2026-12-09.csv - second export proof.
- runtime-results.json - UI navigation/body captures + direct command proof (get_print_settings, get_reports_summary, export metadata).
- db-proof.json - isolated DB proof including reports.export audit rows (2 successful exports recorded).

Notes:
- Automated UI script had selector misses for patient/billing creation in this run, but expense posting persisted (PKR 200.00 posted expense visible in report and DB proof). Report summary/filters/drill-down/export/print-settings/audit were captured.
- Invoice/receipt print windows are implemented in Billing (same local-print pattern) but were not auto-clicked in this headless evidence run to avoid blocking print dialogs; manual QA should confirm print preview/PDF on target Windows printer.

## Tests / gates

- cargo fmt --check PASS (after formatting)
- cargo clippy --all-targets -- -D warnings PASS
- cargo test --all-targets PASS (48 passed; 0 failed)
- npm run lint PASS (2 pre-existing warnings in capture scripts: unused clickText/waitFor)
- npm run typecheck PASS
- npm test -- --run PASS (33 passed)
- npm run build PASS
- cargo build PASS

## Files (main)

- Migration: src-tauri/migrations/0011_reports_print.sql
- Rust: src-tauri/src/domain/reports.rs, src-tauri/src/repositories/reports.rs, src-tauri/src/application/reports.rs, src-tauri/src/commands/reports.rs, src-tauri/src/application/settings.rs (print settings), command/lib/module wiring
- Frontend: src/features/reports/ReportsPage.tsx, src/features/billing/BillingPage.tsx, src/features/settings/SettingsPage.tsx, src/app/App.tsx, src/lib/contracts.ts, src/lib/i18n.ts
- Evidence: scripts/capture-phase-12-runtime.cjs, docs/phase-12-evidence/runtime/*

## Deferred / follow-ups

- Manual QA: confirm invoice/receipt/report print preview on real Windows printer (A4/A5/Thermal80 as configured), PDF save, margins/footers.
- Consider adding a focused Rust test for report summary finance totals + permission gating (current coverage is domain/date/csv escape + existing integration tests; schema assertions updated).
- CSV omits note/description text by default (safer choice recorded); revisit only if clinic requests opt-in.
- Existing deferrals remain: D-030/D-031 WhatsApp manual QA/opt-in proof, Windows 10/11 VM matrix, backup custodian/printer TBD.

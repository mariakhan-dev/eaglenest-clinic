# Phase 10 - WhatsApp Reminders (Manual Only)

## Scope delivered
- Thin vertical slice for local reminder queue + WhatsApp message preparation with **manual send only**.
- Reminder sources shown in queue: follow-up reminder jobs and appointment reminder jobs (from existing scheduling data).
- Template save/list (EN/UR, appointment/follow-up purpose, default per purpose/language).
- Message preparation renders template variables against clinic/patient/appointment-or-follow-up data and builds a wa.me link.
- Manual actions only: copy message, open WhatsApp link (approved hosts only), mark manually sent / skipped / failed.
- Communication log records preparation and manual outcomes. No automatic sending and no "delivered/sent by system" claim.

## Schema / migration
- src-tauri/migrations/0010_whatsapp_manual.sql
- Extends patients with whatsapp_opt_in / whatsapp_opted_out_at (default opt-in).
- Adds whatsapp_templates (name/purpose/language/body/active/default).
- Adds communication_log (manual statuses: prepared, opened, manually_sent, skipped, ailed).
- Extends 
eminder_jobs statuses to include opened, manually_sent, skipped, ailed and adds updated_at/
esolved_at/
esolved_by.

## Rust / backend
- Domain: src-tauri/src/domain/whatsapp.rs (phone normalization, strict template rendering, wa.me URL builder, approved-host check).
- Repo: src-tauri/src/repositories/whatsapp.rs.
- App: src-tauri/src/application/whatsapp.rs (permissions, template upsert/list, reminder queue, prepare, manual outcome logging/audit/status updates).
- Commands: list_reminders_v2, list_whatsapp_templates, upsert_whatsapp_template, prepare_whatsapp_message, 
ecord_whatsapp_manual_outcome, list_communication_log, open_whatsapp_link.
- Opener command uses 	auri-plugin-opener and only opens approved HTTPS WhatsApp hosts (wa.me, pi.whatsapp.com, www.whatsapp.com).

## Frontend
- src/features/reminders/RemindersPage.tsx - reminder queue, template editor, preview, manual open/copy/mark outcome, communication log.
- src/lib/contracts.ts / src/lib/tauri.ts - typed DTOs and command wrappers.
- Nav/route/permissions wired in src/app/App.tsx.
- UI aligned to existing card/page/button styles; money/labels clarified on Billing/Expenses; appointments subtitle clarified as clinic-staff workflow.

## Permissions
- 
eminders.manage (owner, administrator, reception) for queue/prepare/manual outcomes/log.
- 	emplates.manage (owner, administrator) for template save.
- Fail-closed backend checks.

## Tests / gates (actual)
- cd src-tauri; cargo fmt --check PASS
- cd src-tauri; cargo clippy --all-targets -- -D warnings PASS
- cd src-tauri; cargo test --all-targets PASS (46 passed, 0 failed)
- 
pm run lint PASS (warnings only, pre-existing capture scripts)
- 
pm run typecheck PASS
- 
pm test PASS (33 passed)
- 
pm run build PASS
- cd src-tauri; cargo build PASS

## Runtime evidence (native, isolated DB)
- Harness: scripts/capture-phase-10-runtime.ps1 + scripts/capture-phase-10-runtime.cjs (serves built dist/ on 127.0.0.1:5173 for Tauri debug devUrl, isolated EAGLENEST_DB_PATH).
- Evidence: docs/phase-10-evidence/runtime/runtime-results.json and screenshots.
- Proved: follow-up reminder exists in queue; template saved; message prepared with rendered patient/clinic/follow-up values; no unresolved {{...}} placeholders; wa.me link generated (https://wa.me/92...); manual-open button present; "Nothing is sent automatically" shown; manual outcome recorded as manually_sent in UI/log state.
- Manual constraint: the capture did **not** click "Open WhatsApp" to avoid opening a real external app/browser during evidence capture; open uses the approved-host opener command.

## Known limits / not delivered
- No automatic WhatsApp sending, no delivery/read receipts, no gateway integration.
- No bulk broadcast.
- No patient opt-out editor UI (DB columns exist; default opt-in).
- Appointment-reminder queue depends on existing appointment reminder jobs/data.
- WhatsApp open was not clicked in automated evidence (manual-only safety); verified by command allowlist + prepared link.

# Phase 3 - Patients, Appointments, and Queue (vertical slice)

Status: **PASS (host technical gate, 2026-12-05)**. Native runtime evidence is in `docs/phase-3-evidence/runtime/`.

## Scope delivered

- Migration `0003_patients_appointments_queue.sql` (schema 3): `patients`, `patient_alerts`, `appointments`, append-only `appointment_events` (triggers block UPDATE/DELETE), `number_sequences` (patient numbers), `token_sequences` (per-doctor per-day queue tokens), queue/appointment settings defaults.
- Patient registry: create/list/search/get/archive-restore, structured alerts (allergy/condition/warning), patient-number allocation inside the creating transaction (`P-####` sequence), age derived from DOB (not stored).
- Appointments: book (patient + doctor/staff + date/time/duration/type/reason), duplicate active-appointment guard, check-in, status transitions, cancellation/no-show reason required, reschedule with append-only event history.
- Queue/walk-in: walk-in creates a waiting appointment with an atomically allocated token for the doctor/day; queue view grouped by status with call/start/complete/return/skip actions.
- Rust commands (session/permission guarded): `list_patients`, `get_patient`, `create_patient`, `add_patient_alert`, `set_patient_archived`, `list_appointment_staff`, `list_appointments`, `get_queue`, `create_appointment`, `create_walk_in`, `check_in_appointment`, `set_appointment_status`, `reschedule_appointment`.
- React pages: Patients (register/search/detail/alerts/archive), Appointments (book/day list/check-in/cancel), Queue (walk-in + live queue actions). EN/UR labels, permission-gated nav/routes.

## Verification

| Check | Result |
| --- | --- |
| `cargo test --all-targets` | PASS (36 tests) |
| `cargo fmt --check` | PASS |
| `cargo clippy --all-targets -- -D warnings` | PASS |
| `npm run typecheck` / `npm run lint` / `npm run build` | PASS |
| `npm test` | PASS (9 files, 32 tests) |
| Native runtime (real Tauri window, fresh DB) | PASS - see `runtime-results.json` / screenshots |

Runtime proof (`docs/phase-3-evidence/runtime/runtime-results.json`): setup completed; patient `P-1001 Ayesha Bibi` registered + allergy alert added; appointment booked `2026-12-05 09:30` and checked in (token 1); `P-1002 Bilal Ahmed` registered; walk-in added (token 2). Audit contains `patients.create`, `patients.alert.add`, `appointments.create`, `appointments.check_in`, `queue.walk_in`. `cdp-events.json` = no runtime exceptions.

## Notes / deferred

- Reschedule command exists but no reschedule UI yet; patient edit/merge/duplicate-review UI deferred.
- Appointment/queue date defaults use local machine date in UI; Rust walk-in/check-in business date uses clinic timezone (`Asia/Karachi`).
- Doctor availability/leave/slot engine, reminders, follow-ups, and encounter linkage are next slices per plan.
- P0-8 clean Windows VM and D-010 key custodian remain open.

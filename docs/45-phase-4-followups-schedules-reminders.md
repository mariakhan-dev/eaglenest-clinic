# Phase 4 - Appointments, Queue, Follow-ups (vertical slice)

Status: **PASS (host technical gate, 2026-12-06)**. Native runtime evidence is in `docs/phase-4-evidence/runtime/`.

## Scope delivered (this slice)

- Migration `0004_followups_schedules_reminders.sql` (schema 4): `follow_ups`, `clinic_closures`, `doctor_leave`, `reminder_jobs` (local/manual only), reminder settings defaults, `app_meta.schema=4`.
- Follow-ups: create/list/status transition commands with restricted transitions (`due/scheduled/completed/missed/cancelled`), audit rows, and local reminder-job creation on follow-up create.
- Schedules/closures: clinic closure and doctor leave records (add/list) enforced in appointment booking/reschedule (conflict when closed/on leave).
- Reminder jobs: local `reminder_jobs` rows only (`whatsapp_manual`, no automatic sending). Appointment booking creates a reminder job; reschedule cancels/recreates; terminal/cancelled statuses cancel pending appointment reminders.
- Calendar/day-week view: Appointments page supports Day/Week toggle; Week uses `list_appointments_range` command/repo query.
- UI: Follow-ups page (follow-ups list/status actions, reminder jobs list, closures, doctor leave). EN/UR labels added.

## Verification (actual)

| Check | Result |
| --- | --- |
| `cargo test --all-targets` (src-tauri) | PASS (38 passed, 0 failed) |
| `cargo fmt --check` | PASS |
| `cargo clippy --all-targets -- -D warnings` | PASS |
| `npm run typecheck` | PASS |
| `npm run lint` | PASS (pre-existing warning: `scripts/capture-phase-3-runtime.cjs` unused `clickText`) |
| `npm test` | PASS (10 files, 33 tests) after Vitest config fix |
| `npm run build` | PASS |
| Native runtime evidence (real Tauri window) | PASS - see `docs/phase-4-evidence/runtime/runtime-results.json`, screenshots, and `cdp-events.json` (no runtime exceptions) |

## Frontend test timeout fix (explained)

- Symptom: default `vitest run` used forks pool and intermittently failed in this Windows environment with worker startup/timeout errors; two async page tests (`AppointmentsPage` reschedule flow, `SettingsPage` profile load/save) also hit the 5s default timeout under load.
- Fix: switched Vitest to `pool: 'threads'` in `vite.config.ts` (stable worker startup in this environment) and set `testTimeout: 15000` for async-heavy UI tests. Confirmed full suite passes (`npm test`: 10 files, 33 tests).

## Native runtime proof

- Fresh debug DB (`EAGLENEST_DB_PATH` temp data dir) launched with local built frontend (`npm run preview -- --port 5173 --strictPort`) and debug Tauri exe.
- Setup completed; patient `P-1001 Ayesha Bibi` registered, alert added, then edited (name/phone) via Patients UI (`patients-edit.png`).
- Appointment booked for `2026-12-06 09:30`, rescheduled to `10:15` via UI (`appointments-booked.png`, `appointments-rescheduled.png`), week view captured (`appointments-week.png`), then checked in (token 1) and visible in Queue (`queue.png`).
- Follow-ups page created a follow-up (`BP review`, 2026-12-12), added clinic closure (2026-12-25) and doctor leave (2026-12-26) (`followups.png`).
- `runtime-results.json` confirms follow-up/reminder rows, closure/leave rows, and audit actions including `patients.update`, `appointments.create`, `appointments.reschedule`, `appointments.check_in`, `schedule.closure.add`, `schedule.leave.add`, `followups.create`. `cdp-events.json` is empty.

## Deferred / not in this slice

- Full schedule builder UI (working hours/breaks/slot engine), room/resource scheduling, drag-reorder queue.
- Automated reminder delivery (explicitly forbidden before Phase 10; jobs are local/manual only).
- Follow-up linkage to encounter completion (Phase 5+).
- P0-8 clean Windows 10/11 VM matrix and D-010 named key custodian remain open.

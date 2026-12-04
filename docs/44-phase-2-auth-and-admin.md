# Phase 2 - Setup, Authentication, RBAC, and Audit

Status: **PASS (host technical gate, 2026-12-05)**. Native runtime evidence is
in `docs/phase-2-evidence/runtime/`. Source: `docs/35-implementation-plan.md`
Phase 2, `docs/24-authentication-rbac-and-audit.md`,
`docs/25-settings-and-dynamic-configuration.md`,
`docs/12-ui-ux-design-system.md`, `docs/38-ai-development-operating-contract.md`.

## Scope delivered

- Resumable first-run setup: clinic profile + owner account created in one
  transaction; a second setup attempt is rejected with `SETUP_ALREADY_COMPLETE`.
- Login, manual lock, inactivity lock, unlock, sign-out, and password change.
- Argon2id password hashing with per-hash random salts; no shared or default
  password exists anywhere in the product.
- Failed-attempt lockout: 5 failures locks the account for 5 minutes.
- Roles/permissions/scopes stored in SQLite (8 seeded roles, 22 permissions);
  a user has one role and the owner role implies every permission.
- Backend command guards: every business/admin command checks the in-memory
  session and the required permission; route access in React is also gated.
- Last-active-owner safeguard: the owner cannot be disabled or demoted while it
  is the only active owner.
- Append-only audit log: triggers reject `UPDATE` and `DELETE`; login, lock,
  unlock, user changes, settings changes, and setup write redacted summaries.
- Typed settings registry with change history: clinic profile and inactivity
  minutes are stored in settings, not hard-coded in UI logic.
- Inactivity lock default is 15 minutes and is configurable from 1 to 120
  minutes; saving it also updates the live session timer.
- English/Urdu UI for every Phase 2 page, with `Asia/Karachi` date/time
  rendering and RTL switching.
- Safe errors: every UI failure shows the Rust message plus a correlation id,
  never SQL, paths, or raw internals.

## Database (migration `0002_auth_admin.sql`)

| Table | Purpose |
| --- | --- |
| `roles` | Seeded system roles (`owner`, `administrator`, `doctor`, `nurse`, `receptionist`, `accountant`, `pharmacist`, `viewer`) |
| `permissions` | 22 permission codes plus scope defaults |
| `role_permissions` | Role-to-permission grants with scope (`all`, `clinic`, `own`) |
| `users` | Account identity, Argon2id hash, role, active flag, lock state, last login |
| `audit_log` | Append-only security/administration events with correlation id |
| `settings` | Typed key/value registry (JSON value + updated metadata) |
| `settings_history` | Previous values for every settings change |

`app_meta.schema` is bumped to `2`. Audit immutability is enforced by SQLite
triggers, so it holds even if application code is bypassed.

## Application and command surface

Rust layers follow `commands -> application -> domain -> repositories ->
infrastructure`.

Registered commands:

- Auth: `setup_status`, `complete_setup`, `login`, `logout`, `lock_session`,
  `unlock_session`, `session_status`, `change_password`.
- Users and roles: `list_users`, `list_roles`, `create_user`,
  `set_user_active`, `reset_user_password`.
- Audit: `list_audit`.
- Settings: `get_clinic_profile`, `update_clinic_profile`,
  `get_security_settings`, `update_security_settings`.
- Dashboard: `dashboard_summary`.

All write commands validate input, enforce permissions, run in a transaction
where multiple rows change, and append an audit event. `complete_setup` and
`login`/`unlock_session` return a session DTO; the session lives in
`AppState`, never in browser storage.

## UI pages

| Page | Behaviour |
| --- | --- |
| First-run setup | Clinic profile + owner account, inline field errors, one-time guard |
| Login | Username/password, safe failure with correlation id, lockout message |
| Lock screen | Shows signed-in user, unlock or sign out |
| Dashboard | Live user/audit totals, recent audit, app/schema metadata |
| Users & roles | Account list, create account, disable/enable, reset password, role summary |
| Audit log | Search + outcome filter over the append-only log |
| Clinic settings | Clinic profile, inactivity minutes, own password change |

Navigation is permission-gated and hides admin pages from roles that cannot
open them; direct hash access shows a safe "not available for your role" card.
The top bar shows a truthful "Works without internet" property, not a database
health claim. A 30-second `session_status` poll and a frontend inactivity timer
both move the UI to the lock screen when the Rust session expires.

## Verification

| # | Check | Result | Evidence |
| --- | --- | --- | --- |
| 1 | `npm run typecheck` / `npm run lint` / `npm run build` | PASS | strict tsc, oxlint, Vite build |
| 2 | Frontend tests | PASS 31/31 | `src/**/*.test.ts(x)` |
| 3 | Rust tests | PASS 28/28 | `cargo test --all-targets` |
| 4 | `cargo fmt --check` / `cargo clippy --all-targets -- -D warnings` | PASS | clean |
| 5 | Fresh DB migrates to schema 2 with append-only audit triggers | PASS | `application::tests::*`, runtime `dbSchema: 2` |
| 6 | Setup is one-time and creates clinic + owner atomically | PASS | runtime: `setupStatus.needsSetup=false`, second `complete_setup` -> `SETUP_ALREADY_COMPLETE` |
| 7 | Login/lock/unlock/logout work through the real window | PASS | runtime-results: `auth.login`, `auth.lock`, `auth.unlock` audit rows |
| 8 | Wrong password is safe and audited | PASS | `AUTH_INVALID_CREDENTIALS` + correlation id, failure audit row |
| 9 | RBAC hides admin routes from a receptionist | PASS | `App.test.tsx` permission test |
| 10 | Last-owner safeguard | PASS | `application::tests::*` |
| 11 | Settings change updates history and audit | PASS | `application::tests::setup_is_one_time_and_seeds_profile_audit_and_history` |
| 12 | All pages render in the real Tauri window | PASS | `setup.png`, `dashboard.png`, `dashboard-urdu.png`, `users.png`, `audit.png`, `settings.png` |
| 13 | Urdu switches to RTL | PASS | runtime `languageProbe` -> `lang=ur`, `dir=rtl` |
| 14 | Both bundled fonts load | PASS | runtime `fonts.nastaliqLoaded=true`, `naskhLoaded=true` |

## Runtime capture (real Tauri window)

The capture runs against a fresh debug-only database path
(`EAGLENEST_DB_PATH`, compiled out of release builds), performs first-run
setup through the real UI, then exercises the command boundary:

```text
setupStatus.needsSetup            false (after UI setup)
secondSetup                       SETUP_ALREADY_COMPLETE
summary.dbSchema                  2
summary.userCount / active / owner 1 / 1 / 1
roles                             8 system roles
auditBefore                       1 (setup.complete)
badLogin                          AUTH_INVALID_CREDENTIALS
lock -> status                    authenticated=true, locked=true
badUnlock                         AUTH_INVALID_CREDENTIALS
goodUnlock                        session returned
auditAfter                        5 rows: setup, failed login, lock, failed unlock, unlock
logout -> status                  authenticated=false
goodLogin                         session returned
fonts                             Nastaliq=true, Naskh=true
```

`cdp-events.json` contains no exceptions or errors. It contains one Chromium
`verbose` recommendation that the password-change form could include a username
field; this is an accessibility advisory, not an application error.

## Notes and deferred items

- Roles/permissions are seeded and enforced but not editable in the UI yet;
  role editing is a later administration slice.
- Password reset sets a new password directly; a forced-change-on-next-login
  flow (`must_change_password` is stored) is deferred.
- User profile editing, per-user language preference, and audit export are
  deferred.
- The clean Windows 10/11 VM matrix (P0-8) and the D-010 named key custodian
  remain open Phase 0 items and are not part of this gate.
- Clinic visual sign-off of the Phase 2 screens is a human review step; the
  screenshots and UI text dumps are in `docs/phase-2-evidence/runtime/`.

## Reproduce

```powershell
npm run typecheck
npm run lint
npm test
npm run build
cargo fmt --manifest-path src-tauri\Cargo.toml -- --check
cargo clippy --manifest-path src-tauri\Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri\Cargo.toml --all-targets
npx tauri build --debug --no-bundle
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\capture-phase-2-runtime.ps1
```

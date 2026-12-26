# Phase 15 Release/UAT Checklist (manual)

Use this for release-candidate sign-off. Attach screenshots/logs/evidence paths. Any Critical/High blocks release.

## Build / CI
- [ ] CI workflow green on pushed commit (fmt, clippy -D warnings, Rust tests, typecheck, lint, vitest, build).
- [ ] 
pm audit --audit-level=high green (no high/critical). Evidence:
- [ ] cargo audit green / no unresolved RustSec vulnerability. Evidence:
- [ ] Release workflow produces signed installer + .sig + latest.json + SHA-256. Evidence:

## Clean install / VM smoke (Windows 10/11)
- [ ] Clean install on Windows 10: version/build __________
- [ ] Clean install on Windows 11: version/build __________
- [ ] First-run setup, login, lock/unlock, role-limited nav.
- [ ] Create/edit patient, appointment, queue, encounter draft/finalize/amend, invoice draft/post, payment, expense, reminder prepare/manual-open record, report export/print.
- [ ] Offline mode confirmed (no internet). 

## Backup / restore / migration
- [ ] Configure local backup folder; create manual backup; verify backup.
- [ ] Restore staged backup after restart; data intact; pre-restore safety backup created.
- [ ] Corrupt/tampered backup rejected with safe message.
- [ ] Upgrade install from oldest supported version to candidate; migrations apply; data intact.
- [ ] Old backup/restore drill on candidate build. Evidence:

## Signed updates (D-010 resolved before real release)
- [ ] Production public key installed; endpoint HTTPS and owned.
- [ ] Check/download/install signed update succeeds; version/history/audit recorded.
- [ ] Tampered/malformed signature rejected.
- [ ] Offline/timeout check shows non-fatal status; app remains usable.
- [ ] Install blocked during active save/backup/restore-critical activity.
- [ ] Update from oldest supported build works.

## Printer matrix
Record printer model/driver/OS scaling:
| Document | A4 | A5 | Thermal 80mm | Urdu/margins/page breaks |
|---|---|---|---|---|
| Prescription |  |  |  |  |
| Invoice |  |  |  |  |
| Receipt |  |  |  |  |
| Report |  |  |  |  |

## Crash / failure injection
- [ ] Kill during backup copy/write -> no corrupt usable backup; safe error/history.
- [ ] Kill during restore apply -> DB intact or recoverable; marker behavior verified.
- [ ] Kill during update install/staging -> no partial install trusted; app still starts or recovery documented.
- [ ] Disk full / permission denied destination -> actionable safe error.
- [ ] Forced close during save -> transaction atomic; no partial posted/finalized record.

## Security / privacy
- [ ] Permission matrix spot-check (receptionist/doctor/accountant/owner).
- [ ] Locked/expired session blocks protected actions.
- [ ] Logs/support bundle contain no passwords/tokens/PHI/patient content.
- [ ] Backup path rejects UNC/network-synced locations.
- [ ] Update endpoint HTTPS only; no private key in repo/install.
- [ ] Export CSV formula-injection guard confirmed.

## Accessibility / UI
- [ ] Keyboard-only core flows; visible focus; skip link works.
- [ ] 1366x768 and 1920x1080; Windows 125%/150% scaling.
- [ ] English screen has no Urdu/mojibake; Urdu screen uses real Urdu script.
- [ ] Sidebar sections/icons/active state clear; collapse/expand works and persists; narrow-window nav usable.
- [ ] Dashboard quick actions respect role permissions; topbar status/user chip readable.
- [ ] No empty-value placeholder clutter.

## Qualified UAT sign-off
| Role | Name | Date | Pass/Fail | Notes |
|---|---|---|---|---|
| Owner |  |  |  |  |
| Receptionist |  |  |  |  |
| Doctor |  |  |  |  |
| Accountant |  |  |  |  |

## Final release decision
- [ ] Zero Critical/High defects open.
- [ ] Recovery runbook and release notes available.
- [ ] Version/tag approved; draft release promoted after evidence attached.

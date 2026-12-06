# Deferred Items

## Open / blocked (not skipped by choice)
- P0-8 clean Windows 10/11 VM matrix: **Sandbox run PASS on one Windows version; Windows 10/11 matrix pending mentor decision.** User-reported Windows Sandbox sanity run (v1.0.0 install, verified backup, signed update to v1.1.0, data intact, install blocked during active consultation). Screenshots referenced in repo at `docs/phase-0-evidence/P0-8-windows-installer-update/sandbox-run/`. Full clean Windows 10/11 VM matrix/runbook evidence still pending mentor decision.
- D-010 signing/update key custodian: Maria Khan named as custodian. Backup custodian: TBD.

## Product decisions (recorded)
- Printer model: TBD for now.
- Prescription and invoice sample layouts: **Approved by user** (user confirmed layouts are correct; P0-3 mentor visual review approved 2026-12-05; explicit approval recorded 2026-12-06). If this changes, treat as pending and re-review before print rollout.

## Deferred by plan/scope
- Phase 5 Encounter vertical slice (not started in this session).
- Phase 6 Prescriptions vertical slice (not started).
- Phase 7 Investigations/results/documents vertical slice (not started).
- Phase 8 Billing/payments/dues vertical slice (not started).
- Optional inventory (explicitly skipped per instruction).
- Full schedule builder UI (working hours/breaks/slot engine), room/resource scheduling, drag-reorder queue.
- Automated reminder delivery (forbidden before Phase 10; reminder jobs are local/manual only).
- Follow-up linkage to encounter completion (Phase 5+).
- Patient merge/duplicate-review UI, reschedule richer conflict UI.
- Real WhatsApp/credential handling (Phase 10 only; no credentials stored).

## Notes
- No item above is marked PASS unless evidenced. Phase 4 has host technical/runtime evidence in `docs/phase-4-evidence/runtime/`.

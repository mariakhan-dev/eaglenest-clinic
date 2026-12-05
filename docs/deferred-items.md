# Deferred Items

## Open / blocked (not skipped by choice)
- P0-8 clean Windows 10/11 VM matrix: user reported Windows Sandbox sanity check PASS (v1.0.0 install, verified backup, signed update to v1.1.0, data intact, install blocked during active consultation). Screenshots saved by user outside repo. Full clean Windows 10/11 VM evidence still not captured in repo.
- D-010 signing/update key custodian: Maria Khan named as custodian. Backup custodian: TBD.

## Product decisions (user-confirmed)
- Printer model: TBD for now.
- Prescription and invoice sample layouts: confirmed correct by user.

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

# Phase 7 — Investigations, Documents, and Referrals (thin vertical slice)

## Scope delivered
- Data-driven investigation catalog (Settings-style manage via command/UI): name/category/code/specimen/instruction/active flag (no hard-coded test list).
- Investigation orders per patient (optional encounter/doctor link), ordered items, result recording, and explicit review action. Status flow: ordered -> result_received -> reviewed.
- Manual result capture: summary/observed date/facility/notes + manual abnormal flag label (never inferred) and attachment metadata fields (name/path/mime/size/sha256) stored on result row.
- Clinical documents: create draft, explicit finalize (immutable snapshot JSON), amend with reason (revision increments, snapshot preserved as current JSON). Templates table/commands included (data-driven).
- Referrals: create and status update (open/sent/closed/cancelled) with audit.
- Permissions/audit: investigations.manage, documents.manage seeded/mapped; all mutations audited with correlation IDs.
- Dashboard includes unreviewed investigations count (result received, not reviewed).
- EN/UR UI strings for the investigations/documents/referrals page.

## Not delivered / deferred
- File picker/copy-to-managed-attachments storage + checksum verification for result/document files (metadata fields exist; no file import workflow yet).
- Document/letter print/PDF rendering and template placeholder rendering UI (body is stored as entered; render helper exists in domain but not wired).
- Rich result structured fields per test type, reference ranges, and trend views.
- Full referral letter generation from template and communication tracking beyond status.
- Native runtime screenshot evidence was not captured in this pass (see evidence/gates note); backend + Rust integration test cover the slice.

## Evidence
- Rust integration test: investigation_order_result_review_and_document_finalize_are_audited (PASS) covers catalog/order/result/review + document finalize/amend.
- Gates (2026-12-08): cargo fmt --check PASS; cargo clippy --all-targets -- -D warnings PASS; cargo test --all-targets PASS (43 passed); 
pm run lint PASS (2 pre-existing warnings in capture scripts); 
pm run typecheck PASS; 
pm test PASS (33); 
pm run build PASS.

## Safety notes
- No automatic interpretation of results; abnormal flag is manual label only.
- Document finalize is explicit; amendments require reason and preserve snapshot/revision history.
- All writes are local SQLite transactions with audit rows.


## Native runtime evidence (2026-12-08)
- Isolated DB: `docs/phase-7-evidence/runtime/data/clinic.db` (launched with `EAGLENEST_DB_PATH`).
- Screenshots: `docs/phase-7-evidence/runtime/01-setup.png`..`09-doc-amended.png`.
- JSON: `docs/phase-7-evidence/runtime/runtime-results.json`.
- Covered by real Tauri UI flow: setup/login, patient create, investigation catalog + order create, result save, mark reviewed, clinical document draft/finalize/amend. UI text confirms order status `reviewed` and document status `amended` (revision 2).

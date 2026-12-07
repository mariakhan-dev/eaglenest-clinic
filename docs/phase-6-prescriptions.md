# Phase 6 — Prescriptions & Medicine Catalog (thin vertical slice)

## Scope delivered
- Data-driven medicine catalog (medicines table) with Settings UI for add/edit/activate (no hard-coded clinic medicine list).
- Prescription draft linked to a **finalized encounter** (required). Draft saves are explicit (Save draft) and show Saved/Failed state.
- Explicit finalize action with confirmation; finalized prescription gets immutable snapshot (prescription_snapshots) and prescription number (RX- sequence). No autosign/finalize.
- Amendment flow requires reason and creates a new immutable snapshot/version; current record marked amended.
- Print/PDF-ready prescription preview (A4/A5 setting, footer setting, clinic header, patient/encounter context, items, warnings). Uses browser print for PDF.
- Data-driven safety warnings: allergy-alert text match against medicine name/generic returns warnings for doctor review; **never auto-decides, never auto-blocks silently**.
- Permissions: prescriptions.create, prescriptions.finalize (owner/doctor mapped). All mutations audited with correlation IDs.
- EN/UR UI strings for the prescriptions/medicine settings surface.

## Not delivered / deferred
- No diagnosis/dosage/pregnancy/contraindication inference; warnings are simple allergy-text match only (see deferred).
- No auto-copy of previous prescription without explicit review (not implemented; no copy action).
- No external drug database / interaction engine.
- Native UI-driven runtime evidence captured the screens, but the automated UI script did not complete a prescription record in the captured DB (command-driven flow had script arg mismatches). Backend behavior is proven by Rust integration test prescription_draft_finalize_amend_and_print_snapshot (draft warning, finalize snapshot+number, amend snapshot+reason, print payload) and by passing gates.
- Print layout uses HTML preview + browser print (PDF-ready) not a bundled PDF engine; font bundling/PDF fidelity remains a packaging concern.

## Evidence
- docs/phase-6-evidence/runtime/ screenshots + untime-results.json (native Tauri run, 2026-12-07).
- Gates: cargo fmt --check PASS; cargo clippy --all-targets -- -D warnings PASS; cargo test --all-targets PASS (42 passed); 
pm run lint PASS (1 pre-existing warning in scripts/capture-phase-3-runtime.cjs); 
pm test PASS (10 files/33 tests); 
pm run build PASS.

## Safety notes
- Prescription can only be created for finalized/amended encounters.
- Finalize is explicit and confirmed; snapshots are immutable; amendments require reason.
- Allergy warning is displayed to doctor for review; no automatic clinical decision.

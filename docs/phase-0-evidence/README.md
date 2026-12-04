# Phase 0 Evidence

Store sanitized evidence for Phase 0 technical proofs here. Do **not** store secrets, private keys, patient data, license private payloads, raw unsanitized logs, or proprietary credentials.

## Rules

- One subfolder per proof: `P0-1-tauri-command/`, `P0-2-sqlite-wal/`, etc.
- Include a short `result.md` in each proof folder with: date, environment, steps run, pass/fail, blocker notes, and artifact list.
- Keep artifacts minimal and reviewable: screenshots, golden PDFs, checksums, sanitized logs, test summaries.
- Any failed proof must include the observed failure, impact, and proposed fix/decision.

## Expected Layout

```text
phase-0-evidence/
  README.md
  P0-1-tauri-command/
  P0-2-sqlite-wal/
  P0-3-unicode-pdf/
  P0-4-whatsapp-opener/
  P0-5-verified-backup/
  P0-6-signed-license/
  P0-7-signed-updater/
  P0-8-windows-installer-update/
```

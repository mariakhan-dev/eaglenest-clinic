# P0-3 — Unicode English/Urdu PDF Proof

Status: Prepared; evidence rendered on 2026-12-04.

## Goal

Prove that prescriptions and invoices can be produced offline as PDF with
embedded Unicode fonts, mixed English/Urdu text, correct right-to-left
direction, realistic wrapping, and no missing glyphs (tofu) at A4 and A5.

## Pipeline Under Test

- Documents are HTML + print CSS templates with `@font-face` embeds of
  OFL-licensed fonts:
  - `Noto Nastaliq Urdu` (Urdu display/body on documents)
  - `Noto Naskh Arabic` (inline Urdu, tight table cells)
- Rendering uses the Chromium print engine. This is the same engine family as
  WebView2, which Tauri uses at runtime. For repeatable evidence capture, the
  proof harness drives Microsoft Edge headless (`--print-to-pdf`).
- No network access is needed to render; fonts are local files.

This keeps the document templates in HTML/CSS (matching the app's print
preview) instead of introducing a second markup system.

## Fixtures

| Fixture | Paper | Contents |
| --- | --- | --- |
| `templates/prescription-a4.html` | A4 | Clinic header, patient bar (English + Urdu), 3 medicines with Urdu names/frequency/duration, mixed advice paragraph, follow-up, signature line |
| `templates/invoice-a5.html` | A5 | Clinic/patient header, 3 service lines with Urdu labels, PKR totals, amount in English and Urdu words |

## Acceptance Checks

| Check | Method | Expected |
| --- | --- | --- |
| Single page per document | PDF `/Type /Page` count | 1 page |
| Embedded Unicode fonts | PDF `/FontFile`, `/Subtype /Type0`, `/Encoding /Identity-H` | Present |
| Urdu text retained | Decompress PDF streams, inspect `ToUnicode` maps | Urdu codepoints present; no `U+FFFD` |
| No missing-glyph markers | PDF font dictionary scan | No unintended `.notdef` usage |
| Text actually rendered | OCR of the rendered page image | English labels/values found in expected positions |
| Ink present in RTL and LTR regions | Pixel ink coverage | Non-zero on both halves |
| Reproducible output | Render twice, normalize timestamps/IDs, SHA-256 | Identical normalized hash |
| Readability | Human/clinic review of the PNG/PDF | Acceptable mixed-script layout |

## Evidence Files

- `prescription-a4.pdf`, `prescription-a4.png`
- `invoice-a5.pdf`, `invoice-a5.png`
- `pdf-facts.txt` (page/font/embedding/reproducibility facts)
- `unicode-prescription-a4.txt`, `unicode-invoice-a5.txt` (ToUnicode checks)
- `ocr-prescription-a4.txt`, `ocr-invoice-a5.txt` (rendered text check)
- `toolchain.txt`

## Out of Scope / Follow-ups

- Final clinic visual sign-off (P6/P7/P12); the technical render is captured.
- Thermal 80 mm receipt layout (P0/P12 printing proof).
- Urdu UI font strategy for the app shell (P1 i18n); this proof covers documents.
- Font subsetting policy and PDF/A archiving (not required for v1).
- Production print/PDF entry point must be wired through the Tauri app; the
  proof harness uses Edge headless only to make evidence reproducible.

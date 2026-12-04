# P0-3 Result — Unicode English/Urdu PDF

Status: **PASS** — 2026-12-04
Clinic/mentor visual sign-off: **Approved (2026-12-05)** — A4 prescription and A5 invoice layouts approved via mentor review.

## Evidence Summary

| Check | Prescription A4 | Invoice A5 |
| --- | --- | --- |
| Pages | 1 | 1 |
| Embedded font files (`/FontFile`) | 4 | 2 |
| Type0 fonts (`/Subtype /Type0`) | 4 | 2 |
| Identity-H encoding | 4 | 2 |
| ToUnicode maps | 14 | 17 |
| Urdu codepoints in ToUnicode | Present | Present |
| `U+FFFD` replacement chars | 0 | 0 |
| Normalized rerun hash | Identical | Identical |
| OCR found English text | Yes (header, patient, medicines, advice) | Yes (header, services, totals) |

Actual values are in `pdf-facts.txt`, `unicode-*.txt`, and `ocr-*.txt`.

## Observations

- Noto Nastaliq Urdu is embedded and referenced; Noto Naskh Arabic is used for
  inline/table Urdu so rows stay compact.
- RTL text is isolated with `direction: rtl; unicode-bidi: isolate` so mixed
  English/Urdu lines keep their intended order.
- Amounts, dates, and IDs use the locked formats (`PKR`, `DD/MM/YYYY`).
- Both documents fit on one page at their target paper size at the template
  font sizes (10.5 pt body A4, 8.5 pt body A5).
- Output is reproducible after normalizing only PDF timestamps and document ID.

## Known Limitations / Notes

- OCR on this machine has no Urdu language pack, so Urdu was verified through
  PDF `ToUnicode` content (all expected codepoints, no replacement characters)
  and embedded-font checks rather than OCR. Human visual review remains the
  final check.
- The proof harness uses headless Edge for repeatability. Production must call
  the same Chromium/WebView2 print path from the app (or an equivalent
  in-process renderer); this is tracked as an implementation task, not a
  blocker.
- Fonts are OFL-licensed; license texts are stored next to the fonts in
  `proofs/p0-3-unicode-pdf/fonts/`.
- No patient data is real; all fixtures are fictional.

## Verdict

The Unicode/Urdu PDF approach is feasible with no missing-glyph or embedding
blocker. Proceed; schedule clinic readability review with the first real
prescription/invoice templates.

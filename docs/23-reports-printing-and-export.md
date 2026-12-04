# Reports, Printing, and Export

## Report families

- Operations: appointments, queue/wait time, visits, new/returning patients, cancellations/no-shows, follow-ups.
- Clinical management: encounter counts, diagnosis/service summaries, prescriptions/investigations activity, result review backlog. Avoid exposing clinical detail in management summaries unless necessary and permitted.
- Finance: invoices, collections, dues aging, discounts, refunds, expenses, cash, operational net.
- Inventory: stock, movements, purchases, consumption, low stock, expiry.
- Communication: due/prepared/opened/manually-marked messages, skips/failures, consent/suppression; never call these delivery analytics.
- Administration: user activity, audit, backup, license, update, and system health.

## Report interaction

All reports have an explicit date range and timezone, filters, grouping, sort, KPIs, paginated detail, reset, and generated-at context. Saved filter presets are user-scoped. Every summarized number drills into a permission-filtered detail list.

## Export

Support PDF for presentation and CSV/XLSX where a table is useful. Escape spreadsheet formula-leading values. Exports include applied filters, timezone, clinic identity, creator, and generated time. Large exports run in background with progress and safe cancellation.

## Printing

Central Print Settings manages default printer, paper size, margins, copies, and document-specific templates. Always show preview for clinical and financial documents. Handle no printer, unavailable printer, driver failure, cancellation, and paper mismatch without corrupting source records.

## Document snapshot

Finalized documents render from stored snapshots, not today’s mutable catalog/settings. Reprint shows original content and optional “Reprint” label; amendments generate a clearly versioned current document.

## Privacy

Screen, print, PDF, and export permissions are separate. Exports are created in a controlled temporary location, use generated filenames, and are cleaned according to retention Settings. Patient lists default to minimum fields.

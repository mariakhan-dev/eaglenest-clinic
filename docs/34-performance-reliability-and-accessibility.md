# Performance, Reliability, and Accessibility

## Reference dataset

Test at least 50,000 patients, 250,000 appointments, 200,000 encounters, 500,000 clinical document/items, 200,000 invoices, 500,000 ledger events, 100,000 reminders, representative attachments, and five years of dates on ordinary supported Windows hardware.

## Interactive budgets

- App usable shell: target under 2 seconds after database open on normal hardware.
- Exact patient number/phone search: under 150 ms.
- Broad patient/medicine search: under 300 ms after debounce.
- Queue/dashboard refresh: under 500 ms.
- Ordinary draft save/post/finalize: under 700 ms excluding deliberate PDF/print/network work.
- Paginated report initial result: under 1 second for common ranges; large export runs in background.

Budgets are targets verified on agreed reference hardware; measure p50/p95 and document exceptions.

## Database reliability

Use WAL, foreign keys, busy timeout, bounded transactions, justified indexes, query-plan review, pagination, and no N+1 queries. Do not load full histories or blobs for list screens. Cache only rebuildable derived values with clear invalidation.

## Startup/shutdown

Startup validates app directories, schema version, database access, license state, and last recovery marker without blocking on network. Shutdown saves drafts, coordinates writers, performs due backup-on-close, records outcome, and exits. Forced termination recovery detects unfinished staged operations.

## Accessibility

Meet WCAG AA contrast; use semantic labels, keyboard focus, skip/navigation landmarks, dialog focus traps, accessible tables, and text+icon status. Support 200% text zoom where practical and Windows 125%/150% scaling. Never require drag-only interaction or color-only recognition.

## Resilience

Every background task is bounded, cancel-safe before publication, and has retry rules. Update/WhatsApp failure is isolated. Backup/restore/migration use staging and atomic switch. A renderer crash must not corrupt the database; authoritative writes happen in Rust transactions.

## Monitoring without surveillance

Local health metrics cover timing buckets, failure codes, database/attachment size, backup age, and job status without patient content. External telemetry is explicit opt-in and privacy-reviewed.

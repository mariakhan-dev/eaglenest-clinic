# Business Rules and Atomic Transactions

## Authority

React provides guidance and validation feedback. Rust services and database constraints are authoritative. Every important multi-table mutation is one use case with one transaction.

## Patient registration

Within one transaction: normalize inputs, allocate patient number, insert patient/contact/identifier/custom values, record audit event, and return the created summary. Duplicate detection occurs before confirmation but never silently merges people.

## Check-in and queue placement

Validate patient, doctor, service date, and appointment state; allocate the next token under a write lock/unique constraint; transition the appointment; create queue/event rows; audit. Retries with the same idempotency key return the existing queue entry.

## Start/finalize encounter

- Starting requires an active clinician session, patient access, and valid queue/appointment state when linked.
- Finalization validates required configured sections, allergies acknowledgement when relevant, and document items.
- Snapshot patient/doctor/clinic/template content.
- Set encounter final state, complete the queue when configured, create follow-up and billable draft items only according to explicit user choice, and audit in one transaction.
- A finalized encounter is never edited in place. Amendment creates a new version and reason.

## Prescription finalization

Validate prescribing permission and encounter/patient association; snapshot all medicine instructions and identity/branding; allocate document number; finalize; audit. An empty prescription may not be finalized. Warnings inform but do not silently alter the doctor’s order.

## Invoice posting

Calculate subtotal, permitted discounts, taxes, rounding, and total in Rust using minor units. Allocate sequence and insert immutable snapshots. Optional payment posting and allocation occur in the same transaction. The UI never submits trusted totals—only inputs.

## Payments and dues

Payment, allocation, patient ledger entries, invoice status, cash movement, and receipt sequence commit atomically. Overpayment becomes patient credit only after explicit confirmation. Reversal adds equal/opposite events with reason; it does not edit the original.

## Expense and cash closing

Expense creation/void and cash movement are append-only after posting. Closing calculates expected cash from ledger events, records counted cash and difference, and freezes the session. Reopening requires a separate permission and audit reason.

## Inventory

Purchase receipt, dispensing/consumption, return, and adjustment create stock movements atomically with their source document. Available stock is derived from movements. A posted historical movement is reversed, never rewritten.

## Messaging

Creating a reminder/broadcast job snapshots recipient selection and rendered messages after consent/suppression checks. Opening WhatsApp only records `opened`. Only an explicit user action records `sent_manual`; the app must state that delivery is unverified.

## Restore and update

Restore is staged and verified before atomic switch. Before migration or installing an update that may change schema, create a verified safety backup. Update download/signature work never holds a database transaction.

## Concurrency and idempotency

Use unique constraints plus idempotency records for queue allocation, invoice posting, payment receipt, finalization, broadcast generation, backup finalization, and migration. A duplicate click must return the original result or a clear conflict, never duplicate money or documents.

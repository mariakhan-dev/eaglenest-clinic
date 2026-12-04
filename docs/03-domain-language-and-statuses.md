# Domain Language and Statuses

## Canonical terms

- Patient: person receiving care; one durable record per individual.
- Appointment: scheduled intent to visit a doctor.
- Queue entry: operational position for a patient on a date and doctor.
- Encounter/consultation: the clinical record of an actual visit.
- Follow-up: planned future clinical action linked to an encounter.
- Prescription: finalized medicine instructions issued by a doctor.
- Investigation order: request for a lab test, imaging study, or other investigation.
- Service/procedure: configurable billable clinic activity.
- Invoice: priced financial document.
- Payment event: append-only receipt, refund, reversal, or allocation.
- Patient ledger: derived financial activity and running balance.
- Catalog: clinic-managed reusable master data.
- Snapshot: immutable copy of display/clinical/price/branding data used on a finalized document.

## System-controlled state machines

Internal state codes are stable and not deletable. Display labels/colors can be localized in Settings.

### Appointment

`scheduled -> checked_in -> waiting -> in_consultation -> completed`

Alternate terminal paths: `cancelled`, `no_show`. Rescheduling closes the old schedule occurrence and creates a traceable replacement link.

### Encounter

`draft -> finalized -> amended`; authorized void creates `voided` with reason but preserves the record. Only a doctor or permitted clinician may finalize.

### Prescription/investigation/document

`draft -> finalized -> amended|voided`. Printing/exporting never changes clinical content.

### Invoice

`draft -> posted -> partially_paid|paid`; cancellation is a posted reversal, not deletion. Overpayment becomes unapplied patient credit unless refunded.

### Reminder item

`due -> prepared -> opened -> sent_manual|skipped|failed|expired`. “Opened” does not mean delivered. “Sent manual” is the operator’s declaration and must be labeled accordingly.

### License

`trial -> active -> grace -> expired`; also `invalid` for signature/device/time-tamper failure. The license encodes time entitlement only.

### Update

`idle -> checking -> available -> downloading -> verified -> pending_restart -> installed`; failures return to a recoverable state and keep the current application operational.

## Configurable catalogs

Doctors, specialties, rooms, appointment types, appointment durations, queue prefixes, clinical templates, symptoms/complaints, diagnosis favorites, medicine forms/routes/frequencies/durations/instructions, investigations, services, procedures, fee schedules, discount reasons, payment methods, expense categories, stock units/categories, document templates, reminder reasons, WhatsApp templates, tags, referral sources, and custom patient fields.

## Archive rule

Catalog records referenced by history are archived, not deleted. Archived items disappear from new-entry pickers but remain readable in old records. Draft-only unreferenced items may be deleted with permission.

## Dynamic does not mean unsafe

Values that vary by clinic are data. Accounting equations, security checks, signature verification, transactional boundaries, audit requirements, and clinical-document immutability are code-level invariants and must not become casual toggles.

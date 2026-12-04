# Database Design

## Core entity groups

### Identity and administration

`users`, `roles`, `permissions`, `role_permissions`, `user_roles`, `sessions`, `audit_events`, `settings`, `settings_history`, `document_sequences`, `schema_migrations`.

### Clinic catalog

`clinics`, `doctors`, `specialties`, `rooms`, `appointment_types`, `clinical_templates`, `template_sections`, `vital_definitions`, `diagnosis_favorites`, `medicine_catalog`, `medicine_forms`, `medicine_routes`, `dose_frequencies`, `investigation_catalog`, `service_catalog`, `price_schedules`, `payment_methods`, `expense_categories`, `stock_units`, `message_templates`, `document_templates`, `tags`, `custom_field_definitions`.

### Patients and operations

`patients`, `patient_contacts`, `patient_identifiers`, `patient_allergies`, `patient_conditions`, `patient_medications`, `patient_tags`, `patient_custom_values`, `appointments`, `appointment_events`, `queue_entries`, `followups`.

### Clinical

`encounters`, `encounter_vitals`, `encounter_sections`, `encounter_diagnoses`, `encounter_procedures`, `clinical_amendments`, `prescriptions`, `prescription_items`, `investigation_orders`, `investigation_items`, `investigation_results`, `clinical_documents`, `attachments`, `referrals`.

### Finance

`invoices`, `invoice_lines`, `payments`, `payment_allocations`, `patient_ledger_entries`, `refunds`, `expenses`, `cash_sessions`, `cash_movements`.

### Optional inventory

`stock_items`, `stock_batches`, `stock_locations`, `stock_movements`, `suppliers`, `purchases`, `purchase_lines`, `supplier_payments`.

### Messaging and platform

`message_jobs`, `message_recipients`, `message_events`, `communication_preferences`, `backup_history`, `license_events`, `update_events`, `diagnostic_events`, `onboarding_progress`.

## Universal columns

Business tables use stable text IDs, `created_at`, `created_by`, `updated_at`, `updated_by`, and version/row revision where optimistic concurrency is needed. Master data uses `is_active`/`archived_at`, not destructive deletion. Timestamps are UTC; date-only clinical/business concepts remain ISO dates.

## Critical constraints

- Unique normalized clinic patient number.
- Unique active queue token per clinic/doctor/service date as configured.
- Appointment start precedes end.
- Decimal medicine text is stored as text/domain values; money is integer minor units.
- Invoice/payment totals cannot be negative except typed reversal/refund events.
- Payment allocations cannot exceed available payment or invoice balance.
- One finalized encounter snapshot version is current; amendments link to prior version.
- Stock movement quantity cannot be zero; negative availability follows Settings policy and permission.
- Foreign keys are enabled on every connection.
- Posted/finalized records cannot be hard-deleted.

## Index strategy

Index normalized patient name/phone/identifier, patient number, doctor/date appointment queries, active queue order, encounter patient/date, invoice patient/status/date, ledger patient/date, reminder due/status, medicine search tokens, investigation/order status, stock item/batch/location, and audit actor/target/time. Add indexes from measured query plans, not guesses.

## Search normalization

Maintain normalized fields for phone, identity number, names, and searchable codes. Preserve original display text. Support prefix and token search through SQLite FTS only after ordinary indexed queries are measured; keep FTS rebuildable from source tables.

## Snapshot policy

Finalized prescriptions, investigation requests, invoices, receipts, referrals, and certificates store the clinic identity, doctor identity, patient display fields, item labels, instructions, prices, and template version used at finalization. Later Settings/catalog edits cannot retroactively alter historical documents.

## Migrations

Before a schema upgrade, create and verify a pre-migration backup. Run migrations in order, record checksum/version, migrate seed data idempotently, run integrity checks, and start only when the resulting schema is supported.

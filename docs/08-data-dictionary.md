# Data Dictionary

This document defines minimum fields. Exact SQL types and constraints live in migrations and must remain traceable to these meanings.

## Patients

| Field | Meaning |
| --- | --- |
| `id` | Stable internal ID |
| `patient_no` | Human-facing generated number |
| `full_name` | Original display name |
| `normalized_name` | Search-only normalized value |
| `birth_date` / `age_text` | Prefer birth date; allow approximate age when unknown |
| `sex` | Configured clinical demographic value; do not infer |
| `phone` / `normalized_phone` | Display and search/E.164-like normalized values |
| `identity_no` | Optional clinic-defined identity number |
| `address` | Optional contact address |
| `blood_group` | Optional recorded value |
| `communication_consent` | Unknown/allowed/declined with timestamp/source |
| `alert_summary` | Short, permission-controlled alert; not a replacement for structured allergies |
| `archived_at` | Removal from active workflows without destroying history |

## Appointments and queue

Appointments store patient, doctor, clinic/room, type, start/end, source, status, reason, notes, reminder preference, and reschedule chain. Queue entries store service date, doctor, token display/sequence, priority, status, check-in/call/start/end times, and operator.

## Encounters

Encounters store patient, doctor, appointment/queue links, visit type, service date, status, chief complaint summary, clinical-template version, author, finalized time, version, and previous/amended record link. Structured values reside in encounter sections, vitals, diagnoses, procedures, and attachments.

## Prescription items

Store snapshot medicine name, generic/brand fields where used, strength, dosage form, route, dose text, frequency, duration, quantity, timing/food instruction, free instruction, sequence, and catalog reference. Never require a catalog match for a legitimate custom medicine entry.

## Invoices and payments

Invoice fields: number, patient, encounter, issue date/time, currency, subtotal, discount, tax, total, status, snapshot identity, and posting metadata. Lines include service reference plus description/quantity/unit price/discount/tax/total snapshots. Payments include amount, method, reference, received time, payer, status, and reversal link. Allocation rows link payment amounts to invoices.

## Messaging

Templates store stable key, purpose, name, language, body, allowed placeholders, active/default flags, and version. Recipient rows store job, patient, normalized number, rendered-message snapshot, due time, manual status, operator, opened time, manually-confirmed time, and skip/failure reason. Do not store a false WhatsApp delivery/read status.

## Settings

Settings use typed keys with scope (`application`, `clinic`, `user`, `printer`), value JSON, schema version, validation type, sensitivity classification, updated actor/time, and effective date where history matters. Sensitive settings never return to the UI unless necessary.

## Attachments

Store internal path token, original filename, media type detected from bytes, byte size, SHA-256, patient/encounter/order association, uploaded actor/time, category, description, and archive state. Do not store arbitrary absolute paths in business tables.

## Audit events

Store event ID, UTC time, actor/user/session, action code, target type/ID, outcome, reason, correlation ID, device/install ID, and a redacted structured change summary. Never copy whole clinical notes, passwords, license payloads, or message bodies into audit logs.

# Patients and Medical Records

## Patient list

Provide fast search, filters for active/archive/tag/doctor/last visit, configurable columns, duplicate warning, and permission-controlled export. Default columns: patient number, name, age/sex, phone, last visit, next appointment, balance, and alerts.

## Registration workflow

1. Search first by phone/name/ID to reduce duplicates.
2. Show likely matches without blocking a legitimate new record.
3. Enter minimum configured fields; defaults are name plus at least one contact or explicit “no contact”.
4. Add optional demographics, guardian, address, referral source, tags, custom fields, consent, allergies, conditions.
5. Save atomically and choose: Open Profile, Add to Queue, Book Appointment, or Close.

All required fields and custom fields are configured under Settings. Patient number format is configurable; internal ID is never editable.

## Profile layout

Header contains identity, contacts, important alerts, next appointment, current balance, and primary action. Tabs: Overview, Timeline, Consultations, Prescriptions, Investigations, Documents, Billing & Dues, Appointments, Communication, Audit (permission-based).

## Clinical alerts

Allergies and critical cautions are structured, dated, sourced, and require permission to edit. Alerts appear prominently during consultation/prescription but do not replace clinical judgment. Dismissal is per-view; removing an alert is an audited clinical change.

## Duplicate handling

Only permitted users can merge after a side-by-side review. Merge selects surviving identity values, reassigns dependent records transactionally, records old IDs, and creates a permanent audit event. Never merge automatically and never reuse a removed patient number.

## Archive/deletion

Patients with clinical/financial history are archived. Approved permanent deletion applies only under explicit clinic policy and owner permission, uses a preview of affected records, requires a reason, and must not violate immutable financial/clinical history. Prefer anonymization/export plus archival where full deletion is unsafe.

## Attachments

Support approved image/PDF types with size limits, meaningful category, description, preview, and checksum. Never execute attachments. Patient files are stored under generated internal paths and included in verified backups.

## Privacy

Export, print, merge, archive, sensitive contact edit, and full-history view use separate permissions. Search results expose only what is necessary. Recent-patient lists are user-scoped and clearable without deleting records.

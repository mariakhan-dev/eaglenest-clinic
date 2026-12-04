# Product Vision and Scope

## Vision

Create a fast, trustworthy clinic workspace that lets a doctor or clinic team manage the complete visit without paper duplication or internet dependency. The interface must feel like intentional commercial software: calm, readable, consistent, and usable during a busy consultation.

## Primary users

- Clinic owner: setup, oversight, finance, users, backups, licensing, and settings.
- Doctor: queue, encounters, clinical history, prescriptions, investigations, documents, and follow-ups.
- Receptionist: patient registration, appointments, queue, receipts, and prepared reminders.
- Nurse/assistant: vitals, preliminary notes, queue, and authorized procedure entries.
- Accountant: invoices, payments, expenses, closing, dues, and finance reports.
- Pharmacist/storekeeper: optional inventory and dispensing workflows.
- Auditor/viewer: permission-limited read access.

## Product editions

Version 1 is one product with time-based licensing only; licensing must not enable or disable modules. Functional modules may be enabled in Settings to keep the interface simple for a particular clinic.

- Single-doctor setup: one main doctor, lightweight queue and billing.
- Multi-doctor setup on one workstation: doctor selection and separate schedules/reporting.
- Future LAN edition: multiple computers using an application server. See `39-future-lan-and-multi-device-edition.md`.

## In scope

Patients, appointments, walk-ins, queue, follow-ups, vitals, consultations, diagnoses, prescriptions, investigations, attachments, referrals, certificates, dynamic services/procedures, billing, partial payments, patient dues, expenses, optional inventory, reports, WhatsApp-assisted reminders/broadcasts, users/RBAC, audit, settings, printing/PDF/CSV, backup/restore, time-based licensing, branding/localization, guided onboarding, diagnostics, and signed online updates.

## Explicitly out of scope for version 1

- Automated medical diagnosis or treatment decisions.
- Direct WhatsApp sending, delivery receipts, chat scraping, browser automation, or unofficial WhatsApp session storage.
- Cloud patient portal, telemedicine, online booking, insurance claims, e-prescribing networks, and national health-record exchange.
- Multi-computer concurrent database access.
- Full hospital admission, wards, beds, operation theatre, inpatient medication administration, or ambulance dispatch.
- Full laboratory analyzer integration; orders/results are supported, and integration can be added later.

## Success measures

- A returning patient can be found and added to the queue in under 20 seconds.
- A routine appointment can be booked in under 30 seconds.
- A doctor can review the relevant history and produce a routine prescription without unnecessary navigation.
- Money, dues, and stock remain consistent after failure or duplicate clicks.
- The app remains usable without internet; failed update or WhatsApp opening never blocks clinical work.
- A verified backup is available after every successful normal close when backup-on-close is enabled.

## Assumptions requiring product-owner review

- Initial deployment target is Windows 10/11 64-bit.
- Version 1 uses one local SQLite database on one computer.
- Clinic staff will manually press Send in WhatsApp.
- The clinic controls consent, retention, and local policy for patient messaging and records.

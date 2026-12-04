# Default Seed Data

## Rule

Seed data exists to reduce setup time, not to impose clinical or business facts. Every clinic-varying seed item is editable/archivable, uses a stable system seed key, and is inserted idempotently. Updates never overwrite user modifications. Prices, diagnostic rules, medicine doses, reference ranges, and clinical instructions are blank unless the clinic approves them.

## Suggested roles

Owner, Administrator, Doctor, Receptionist, Nurse/Assistant, Accountant, Pharmacist/Storekeeper, Viewer/Auditor. Seed permission mappings are conservative and reviewed during setup.

## Appointment types and reasons

New Consultation, Follow-up, Procedure, Walk-in/Urgent. Seed cancellation reasons: Patient Request, Doctor Unavailable, Clinic Closed, Scheduling Conflict, Other. These are labels, not fixed workflow code.

## Vitals

Temperature, systolic/diastolic blood pressure, pulse, respiratory rate, oxygen saturation, weight, height, and BMI. Units, enabled state, ordering, and sanity bounds require clinic review. Do not seed diagnostic thresholds.

## Clinical template

General Consultation sections: Chief Complaint, History of Present Illness, Relevant History, Current Medicines, Allergies, Vitals, Examination, Assessment/Diagnosis, Plan, Procedures, Prescription, Investigations, Advice, Follow-up. All sections are editable/versioned.

## Medicine helper catalogs

Seed dosage forms and routes/frequencies as language-ready labels only, for example Tablet, Capsule, Syrup, Injection, Cream; Oral, Topical, IM, IV; Once Daily, Twice Daily, Three Times Daily, As Needed. Do not seed branded medicines, doses, or durations as prescribing defaults without clinic review.

## Investigation categories

Laboratory, Imaging, Procedure, Other. Do not hard-code actual tests as mandatory. Optional common names can be imported as inactive suggestions after clinic approval.

## Services and finance

Seed Consultation and Follow-up service shells with blank/zero prices requiring confirmation. Payment methods: Cash, Card, Bank Transfer, Other. Expense categories: Rent, Utilities, Salaries, Supplies, Maintenance, Transport, Marketing, Other. All are configurable.

## WhatsApp templates

Use privacy-minimized editable templates:

- Appointment confirmation: `Dear {patient_first_name}, your appointment with {doctor_name} at {clinic_name} is scheduled for {appointment_date} at {appointment_time}. Contact: {clinic_phone}.`
- Upcoming reminder: `Reminder from {clinic_name}: your appointment is on {appointment_date} at {appointment_time}. Please contact us if you need to reschedule.`
- Follow-up: `Dear {patient_first_name}, this is a reminder that your follow-up at {clinic_name} is due on {followup_date}. Please contact us to book.`
- Document ready: `Dear {patient_first_name}, your requested document/report is ready at {clinic_name}. Contact: {clinic_phone}.`
- Balance: `Dear {patient_first_name}, our records show a pending balance of {balance_amount} at {clinic_name}. Please contact us if you need details.`

The clinic must review wording, consent, language, and contact information during setup. Avoid diagnosis/medicine/result placeholders by default.

## Demo data

Create clearly fictional records with a `demo_dataset_id` marker. No real-looking national identity numbers or sensitive diagnoses. Removing demo data deletes only marked demo rows/files and leaves configuration intact unless the user chooses a clean reset.

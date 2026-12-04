# Appointments, Queue, and Follow-ups

## Dynamic scheduling configuration

Settings owns clinic days/hours, doctor availability, leave/closures, appointment types, durations, buffers, overbooking rule, slot rounding, token prefix/sequence, queue priority labels, reminder timing, cancellation/no-show reasons, and whether walk-ins are allowed.

## Appointment workflow

1. Select/find/create patient.
2. Select doctor, appointment type, and date.
3. Show valid slots computed from working hours, breaks, leave, existing bookings, duration, and overbooking rules.
4. Enter reason and reminder preference.
5. Confirm and optionally prepare a WhatsApp confirmation.

Reschedule, cancel, and no-show actions require configured reasons where applicable and append appointment events. Never erase the original timing/history.

## Walk-in/check-in

Find/create patient, select doctor and visit type, confirm fee if desired, create/check-in appointment as configured, allocate token, and open the queue. Duplicate check-in for the same active patient/doctor/date warns and requires explicit resolution.

## Queue

Queue groups by doctor and service date. Default order is priority then token/check-in time; settings may allow drag reorder with permission and audit. States: waiting, called, in consultation, completed, skipped, cancelled. Show elapsed wait and one clear next action.

## Doctor workflow

Doctor sees own queue, opens patient summary, calls/starts consultation, records encounter, then completes or returns the patient to waiting with a reason. A queue item cannot be actively consulted by two sessions in the future LAN edition.

## Follow-ups

At encounter completion, doctor may set date/date range, doctor, reason, priority, reminder timing, and notes. Follow-up statuses: due, scheduled, completed, missed, cancelled. Scheduling links the appointment; completion links the new encounter. Overdue follow-ups appear in dashboard and reminder center.

## Calendar views

Day and week are primary; month provides occupancy overview. Filters include doctor, room, type, status, and patient. The calendar supports keyboard creation and avoids tiny unreadable cards. Printing creates a privacy-aware appointment list.

## Edge cases

Handle clinic closure, doctor leave, overlapping duration, midnight boundary, timezone change, duplicate token, past booking, patient cancellation, and application restart while a consultation is open. Business date uses configured clinic timezone, not OS timezone assumptions.

# Dashboard and Navigation

## Navigation groups

- Workspace: Dashboard, Appointments, Queue.
- Clinical: Patients, Consultations, Prescriptions, Investigations, Documents.
- Finance: Billing, Patient Dues, Expenses, Cash.
- Stock: Inventory, Purchases, Suppliers; hidden when disabled in Settings.
- Communication: Reminders, Broadcasts, Templates.
- Management: Reports.
- Administration: Users & Roles, Audit, Backup & Restore, Settings, License & Updates, Help.

Only permitted and enabled modules appear. Settings remains the single location for configuration.

## Dashboard hierarchy

1. Operational header: working date, selected doctor, clinic open/closed state, global search.
2. Quick Add: Register Patient, Book Appointment, Add Walk-in, Start Consultation, Create Invoice, Record Expense. Users can reorder/hide permitted actions in Settings.
3. Today strip: appointments, waiting, in consultation, completed, follow-ups due.
4. Main queue panel: token, patient, arrival/wait time, doctor, visit type, status, one primary next action.
5. Schedule panel: next appointments and gaps.
6. Alerts: allergies requiring acknowledgement, overdue follow-ups, unpaid balances, low stock/expiry, failed backup, expiring license, available update.
7. Financial summary: shown only with permission, with date context and link to reports.

## Rules

- Dashboard values come from one Rust summary use case with explicit clinic timezone.
- Privacy mode can mask patient names/phones in waiting-room-visible environments.
- License/update promotions must not dominate clinical alerts.
- Clicking a metric opens its filtered source list; no dead cards.
- The dashboard refreshes after relevant mutations and supports manual refresh without losing local drafts.

## Global patient search

Search patient number, normalized name, phone, and configured identity number. Results show only minimum disambiguating data. Keyboard actions: open profile, add to queue, book appointment, or start authorized walk-in flow.

## Lock screen

After the configurable inactivity period (default 15 minutes), cover all patient information and require password/PIN-based reauthentication as configured. Do not terminate the draft; preserve it securely and prevent other users from viewing it.

# Requirements Traceability Matrix

| Requirement area | Primary specification | Architecture/data | Verification |
| --- | --- | --- | --- |
| Offline core | `01`, `02` | `04`, `05`, `10` | `33`, `36` |
| Dynamic configuration | `03`, `25`, `37` | `07`, `08`, `09` | `33`, `36` |
| Patients | `14` | `07`–`10` | `33`, `36` |
| Appointments/queue/follow-up | `15` | `03`, `07`–`10` | `33`, `36` |
| Encounters/vitals | `16` | `03`, `07`–`10` | `31`, `33`, `36` |
| Prescriptions | `17` | `07`–`10` | `31`, `33`, `36` |
| Investigations/documents | `18` | `07`–`10` | `31`, `33`, `36` |
| Services/billing/dues | `19` | `07`–`10` | `20`, `33`, `36` |
| Expenses/cash | `20` | `07`–`10` | `23`, `33`, `36` |
| Inventory | `21` | `07`–`10` | `23`, `33`, `36` |
| WhatsApp/manual broadcasts | `22` | `04`, `08`–`10`, `25` | `31`, `33`, `36` |
| Reports/print/export | `23` | `08`–`12` | `31`, `33`, `36` |
| Auth/RBAC/audit | `24` | `07`–`10` | `31`–`33`, `36` |
| Settings | `25` | `03`, `07`–`11` | `33`, `36`, `37` |
| Time-only licensing | `26` | `04`, `05`, `10` | `31`, `33`, `36` |
| Backup-on-close/restore | `27` | `04`, `07`, `09`, `10` | `32`–`36` |
| Online signed updates | `28` | `04`, `05`, `10` | `31`–`36` |
| Branding/globalization | `29` | `08`, `11`, `12`, `23`, `25` | `33`, `36` |
| Onboarding/help/demo | `30` | `11`–`13`, `25` | `33`, `36` |
| Security/privacy/safety | `31` | all implementation documents | `33`, `36` |
| Diagnostics | `32` | `04`, `10`, `25` | `31`, `33`, `36` |
| Performance/accessibility | `34` | `04`, `05`, `07`, `11`, `12` | `33`, `36` |
| Implementation sequence | `35` | all | phase exit gates |
| AI coding behavior | `38` | all | code review and handoff |
| Future multi-device | `39` | `04`, `07`, `09`, `10` | future test plan |

## Maintenance rule

When a requirement changes, update the functional document, impacted business/database/UX/platform documents, acceptance criteria, tests, and this matrix together. A new configurable value must map to Settings/catalog, validation, permission, audit policy, migration/seed behavior, UI, and tests.

## Locked-request verification

- EagleNest POS-style time license with separate mobile-accessible generator: `26`.
- Automatic backup on clean close and pre-update/pre-migration: `27`.
- Common brand globalization/localization: `29`.
- Online signed updates: `28`.
- Ready-made WhatsApp reminders/broadcasts with user pressing Send: `22`.
- Entire app configurable from Settings: `25`.
- Simple workflows: module documents `13`–`23` and UX `12`.
- Dynamic rather than hard-coded variable data: `03`, `25`, `37`, enforced by `38`.
- Full staged build instructions: `35` and product acceptance `36`.

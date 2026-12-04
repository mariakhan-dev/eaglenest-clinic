# Project Structure

```text
clinic-management/
├── docs/
├── src/
│   ├── app/                  # router, providers, shell
│   ├── features/
│   │   ├── auth/
│   │   ├── dashboard/
│   │   ├── patients/
│   │   ├── appointments/
│   │   ├── queue/
│   │   ├── encounters/
│   │   ├── prescriptions/
│   │   ├── investigations/
│   │   ├── documents/
│   │   ├── billing/
│   │   ├── expenses/
│   │   ├── inventory/
│   │   ├── messaging/
│   │   ├── reports/
│   │   ├── users/
│   │   ├── audit/
│   │   ├── settings/
│   │   ├── backup/
│   │   ├── licensing/
│   │   ├── updates/
│   │   └── help/
│   ├── components/          # shared primitives only
│   ├── lib/                 # invoke gateway, formatting, i18n
│   ├── styles/              # tokens and global styles
│   └── test/
├── src-tauri/
│   ├── capabilities/
│   ├── migrations/
│   ├── resources/
│   └── src/
│       ├── commands/
│       ├── application/
│       ├── domain/
│       ├── repositories/
│       ├── infrastructure/
│       ├── dto/
│       ├── security/
│       ├── errors/
│       └── lib.rs
├── tests/
│   ├── e2e/
│   ├── fixtures/
│   └── golden-documents/
├── scripts/
└── .github/workflows/
```

## Frontend feature contract

Each feature owns `api.ts`, `queries.ts`, `schemas.ts`, `types.ts`, `routes.tsx`, `components/`, `pages/`, and `tests/`. Feature code may import shared primitives but not reach into another feature’s internal components. Cross-feature actions call an application-level use case.

## Rust organization

- `commands`: thin Tauri adapters; no SQL or calculations.
- `application`: one module per use-case family and transaction boundary.
- `domain`: framework-independent types, policies, calculations, and state machines.
- `repositories`: traits and SQLite implementations.
- `infrastructure`: database, files, printing, PDF, backup, WhatsApp opener, updater, licensing, logs.
- `dto`: stable request/response structures; never expose raw database rows.

## Migration rules

Each schema change receives one ordered immutable migration and an upgrade test from the oldest supported schema. Data migrations are resumable or transactional. Seed-data updates use stable keys and never overwrite clinic-edited rows.

## Documentation placement

Copy this package into the project’s `docs/` directory. The coding agent must update requirements, migration notes, acceptance criteria, and traceability in the same pull request as any behavior change.

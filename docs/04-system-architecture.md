# System Architecture

## Runtime architecture

```text
React/TypeScript UI
        |
typed invoke gateway
        |
Tauri command adapters
        |
Rust application services
        |
domain rules + authorization + transactions
        |
repositories / infrastructure adapters
        |
SQLite + managed attachment store + OS services
```

The UI has no direct database, filesystem, license, updater, printer, or operating-system access. Every trusted operation passes through a typed Tauri command and is revalidated in Rust.

## Layers

1. Presentation: routes, view models, forms, tables, navigation, accessibility, and feedback.
2. Command adapter: deserialize DTO, require session, call one use case, map safe errors.
3. Application: workflow orchestration, permissions, idempotency, transaction boundaries, audit intent.
4. Domain: entities, policies, state transitions, calculations, invariants.
5. Repository ports: domain-oriented persistence interfaces.
6. Infrastructure: SQLite/SQLx, files, PDF, printer, clock, IDs, WhatsApp URL opener, licensing, backup, updater, logs.

## Application state

`AppState` contains the database pool, current-session manager, service registry, write coordinator, settings cache with invalidation, app directories, clock, ID generator, report engine, backup coordinator, license verifier, updater facade, and redacted logger. Do not use uncontrolled global mutable variables.

## Write coordination

- WAL mode, foreign keys, busy timeout, and an explicit synchronous policy are applied on every connection.
- Complex writes run through a single application transaction boundary.
- File-producing operations stage files, commit database metadata, and atomically publish or clean staged files.
- Commands that can be repeated carry an idempotency key.
- Background tasks do not keep a write transaction open during slow PDF, network, or image work.

## Local file layout

Use the OS-provided Tauri application data/config/cache directories:

- `data/clinic.sqlite3`
- `files/patients/<generated-id>/...`
- `templates/`
- `backups/` only if the user selects the internal destination
- `logs/`
- `cache/exports/` and `cache/update/`

Never build paths from patient names or original filenames. Store original display names as metadata and use generated internal names.

## Online boundary

Only narrow infrastructure adapters may use the network:

- Update endpoint/artifact download.
- Opening a validated HTTPS WhatsApp URL in the system browser/app.
- Explicit opt-in diagnostic upload if later enabled.

Network failure is returned as an action-specific result and cannot prevent local login, consultation, billing, printing, or backup.

## Single-computer boundary

SQLite must reside on the same machine as the running app. Do not synchronize the live database file through OneDrive/Google Drive and do not open it from a network share. Only completed, closed backup packages may be copied to a synced folder.

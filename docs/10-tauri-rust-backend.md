# Tauri and Rust Backend

## Command conventions

Commands deserialize a versioned request, resolve authenticated actor, call one application service, and map the result to a safe DTO. Commands contain no SQL, business calculations, or permission lists.

Example shape:

```rust
#[tauri::command]
async fn finalize_encounter(
    state: State<'_, AppState>,
    request: FinalizeEncounterRequest,
) -> Result<EncounterDto, AppErrorDto> {
    let actor = state.sessions.require_user()?;
    state.encounters.finalize(actor, request).await.map_err(Into::into)
}
```

## Command families

- Session: login, logout, current user, lock, unlock, password operations.
- Patients: search, details, create/update/archive, duplicate candidates, merge, timeline.
- Schedule: appointment CRUD, calendar, check-in, queue list, call/start/complete, follow-ups.
- Clinical: draft/finalize/amend encounters, vitals, prescriptions, investigations, documents, attachments.
- Finance: service catalog, invoices, payments, allocations, reversals, dues, expenses, cash closing.
- Inventory: items, batches, movements, purchases, adjustments, expiry/low-stock.
- Messaging: templates, due reminders, broadcast draft, render preview, open WhatsApp, manual outcome.
- Reporting: summaries, paginated detail, PDF/CSV generation.
- Administration: users, roles, permissions, settings, audit, backups, licensing, updates, help, diagnostics.

## Authorization

Each application service declares required permissions and applies record scope. UI navigation hiding is convenience only. The backend checks the actor on every read/export/write and prevents a user from granting permissions they do not possess.

## Validation

- Normalize phones, identifiers, dates, codes, and whitespace centrally.
- Revalidate all Zod-checked inputs in Rust.
- Enforce configurable required fields using a versioned settings schema.
- Return field errors for correctable input; never leak SQL, paths, keys, or sensitive record content.

## Error DTO

Include stable code, user-safe message, optional field map, retryable flag, and correlation ID. Categories include `VALIDATION`, `UNAUTHORIZED`, `FORBIDDEN`, `NOT_FOUND`, `CONFLICT`, `INVALID_STATE`, `DATABASE_BUSY`, `DISK_FULL`, `FILE_INVALID`, `PRINT_ERROR`, `BACKUP_ERROR`, `LICENSE_ERROR`, `UPDATE_ERROR`, `NETWORK_UNAVAILABLE`, and `INTERNAL`.

## Background tasks

Run backup verification, exports, large PDFs, update download, attachment thumbnails, and maintenance away from the UI thread. Emit bounded progress; permit cancellation before final atomic publication. Persist only tasks that must survive restart.

## OS and path safety

Use Tauri-managed app directories. Canonicalize selected paths and verify their scope. Decode and validate attachment media; limit size/dimensions. Use temporary files and atomic rename. The URL opener accepts only a fully constructed validated HTTPS WhatsApp URL.

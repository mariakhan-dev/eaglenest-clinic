# Future LAN and Multi-device Edition

## Problem

A clinic may need reception, doctor, nurse, and billing computers to work concurrently. A local SQLite file cannot be safely shared by placing it on a Windows network share or synchronized folder.

## Target architecture

Run one clinic-local server service on a designated host computer with PostgreSQL or a server-owned database and authenticated API/WebSocket events. Tauri clients connect over the trusted local network. Internet remains unnecessary for clinic operations.

```text
Reception Tauri ----\
Doctor Tauri --------> Clinic LAN API -> server database + file store
Billing Tauri -------/          |
                              backups
```

The existing domain/application services should be portable behind an API boundary. Do not duplicate rules between standalone and LAN editions.

## Required capabilities

- Server discovery plus explicit address fallback.
- Device/user authentication, TLS or equivalent protected local channel, role/scope enforcement.
- Concurrent queue/encounter locks with clear takeover/recovery.
- Server-owned sequence/idempotency/transactions.
- Real-time queue and schedule events with reconnect/resync.
- Central attachment/print/report access rules.
- Server backup-on-shutdown/schedule/manual and client-visible health.
- Version compatibility handshake; coordinated signed updates.

## Migration path

1. Validate a standalone backup.
2. Install/configure clinic server and owner.
3. Import clinic data through a versioned migration tool.
4. Verify counts, documents, balances, attachments, users, and audit.
5. Configure clients and printers.
6. Pilot one workflow, then cut over; retain rollback snapshot.

## Offline nuance

LAN edition is internet-independent but clients require the clinic server. Do not promise that each client can independently edit offline and merge later without a dedicated synchronization/conflict design. A disconnected client should show a clear read-safe/reconnect state rather than inventing writes.

## Licensing

Keep time-only entitlement. A future license may bind to the clinic server installation instead of every client, but this is a licensing-model decision requiring migration/reissue; do not add feature flags.

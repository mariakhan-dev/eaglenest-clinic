/**
 * Wire contracts shared with Rust commands.
 *
 * Keep these aligned with the `#[serde(rename_all = "camelCase")]` DTOs in
 * `src-tauri/src/commands`. Every response carries a schema version so the UI
 * can fail safely if a mismatched backend is ever loaded.
 */

export interface DatabaseHealth {
  ready: boolean;
  schema: number;
  migrationsApplied: number;
  integrity: string;
  journalMode: string;
  foreignKeys: boolean;
  busyTimeoutMs: number;
}

export interface HealthSnapshot {
  schemaVersion: number;
  correlationId: string;
  sessionId: string;
  status: 'ok' | 'degraded';
  appVersion: string;
  startedAt: string;
  targetOs: string;
  database: DatabaseHealth;
}

export interface AppInfo {
  schemaVersion: number;
  correlationId: string;
  sessionId: string;
  name: string;
  version: string;
  identifier: string;
  startedAt: string;
  targetOs: string;
}

export const SUPPORTED_DTO_SCHEMA_VERSION = 1;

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

export interface SetupStatus {
  schemaVersion: number;
  needsSetup: boolean;
  completedAt: string | null;
  clinicName: string | null;
  userCount: number;
}

export interface SessionUser {
  id: string;
  username: string;
  displayName: string;
  roleKey: string;
  roleName: string;
  isOwner: boolean;
  permissions: string[];
}

export interface SessionResult {
  schemaVersion: number;
  session: SessionUser;
  inactivityMinutes: number;
}

export interface SessionStatus {
  schemaVersion: number;
  authenticated: boolean;
  locked: boolean;
  user: SessionUser | null;
  inactivityMinutes: number;
}

export interface CompleteSetupRequest {
  clinicName: string;
  clinicPhone: string;
  clinicAddress: string;
  registrationText: string;
  ownerName: string;
  username: string;
  password: string;
  passwordConfirm: string;
}

export interface UserDto {
  id: string;
  username: string;
  displayName: string;
  roleKey: string;
  roleName: string;
  isOwner: boolean;
  isActive: boolean;
  mustChangePassword: boolean;
  lastLoginAt: string | null;
  createdAt: string;
}

export interface RolePermissionDto {
  code: string;
  scope: string;
}

export interface RoleDto {
  id: string;
  key: string;
  name: string;
  description: string;
  isSystem: boolean;
  permissions: RolePermissionDto[];
}

export interface CreateUserRequest {
  username: string;
  displayName: string;
  roleKey: string;
  password: string;
  passwordConfirm: string;
}

export interface AuditDto {
  id: string;
  occurredAt: string;
  actorUserId: string | null;
  actorName: string;
  action: string;
  targetType: string | null;
  targetId: string | null;
  outcome: 'success' | 'failure' | 'denied';
  summary: string;
  correlationId: string | null;
}

export interface ClinicProfile {
  name: string;
  phone: string;
  address: string;
  registrationText: string;
}

export interface UpdateClinicProfileRequest {
  name: string;
  phone: string;
  address: string;
  registrationText: string;
}

export interface SecuritySettings {
  inactivityMinutes: number;
}

export interface DashboardSummary {
  schemaVersion: number;
  clinicName: string;
  appVersion: string;
  dbSchema: number;
  userCount: number;
  activeUserCount: number;
  ownerCount: number;
  auditTotal: number;
  auditLast24h: number;
  setupCompletedAt: string | null;
  user: SessionUser;
  recentAudit: AuditDto[];
}

export const SUPPORTED_DTO_SCHEMA_VERSION = 1;

export const PERMISSIONS = {
  dashboardView: 'dashboard.view',
  usersManage: 'users.manage',
  auditView: 'audit.view',
  settingsManage: 'settings.manage',
} as const;

export function hasPermission(user: SessionUser | null, permission: string): boolean {
  if (!user) return false;
  return user.isOwner || user.permissions.includes(permission);
}

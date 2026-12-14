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
  unreviewedInvestigations: number;
  setupCompletedAt: string | null;
  user: SessionUser;
  recentAudit: AuditDto[];
}

export const SUPPORTED_DTO_SCHEMA_VERSION = 1;

export interface PatientDto {
  id: string;
  patientNumber: string;
  fullName: string;
  phone: string | null;
  gender: 'female' | 'male' | 'other' | 'unknown';
  dateOfBirth: string | null;
  age: number | null;
  guardianName: string | null;
  address: string | null;
  notes: string;
  isArchived: boolean;
  lastVisitDate: string | null;
  nextAppointmentDate: string | null;
  alertCount: number;
  createdAt: string;
}

export interface PatientAlertDto {
  id: string;
  kind: 'allergy' | 'condition' | 'warning';
  text: string;
  createdAt: string;
}

export interface PatientDetailDto {
  patient: PatientDto;
  alerts: PatientAlertDto[];
}

export interface CreatePatientRequest {
  fullName: string;
  phone: string;
  gender: string;
  dateOfBirth: string;
  guardianName: string;
  address: string;
  notes: string;
}

export interface UpdatePatientRequest extends CreatePatientRequest {}

export interface StaffDto {
  id: string;
  displayName: string;
  roleName: string;
}

export interface AppointmentDto {
  id: string;
  patientId: string;
  patientNumber: string;
  patientName: string;
  doctorId: string;
  doctorName: string;
  serviceDate: string;
  startTime: string;
  durationMinutes: number;
  appointmentType: string;
  reason: string;
  status:
    | 'booked'
    | 'waiting'
    | 'called'
    | 'in_consultation'
    | 'completed'
    | 'no_show'
    | 'cancelled'
    | 'skipped';
  tokenNumber: number | null;
  feeMinor: number | null;
  checkedInAt: string | null;
  createdAt: string;
}

export interface QueueDto {
  date: string;
  waiting: number;
  called: number;
  inConsultation: number;
  completed: number;
  skipped: number;
  entries: AppointmentDto[];
}

export interface CreateAppointmentRequest {
  patientId: string;
  doctorId: string;
  serviceDate: string;
  startTime: string;
  durationMinutes: number;
  appointmentType: string;
  reason: string;
}

export interface WalkInRequest {
  patientId: string;
  doctorId: string;
  appointmentType: string;
  reason: string;
}

export interface RescheduleRequest {
  serviceDate: string;
  startTime: string;
  durationMinutes: number;
}

export interface FollowUpDto {
  id: string;
  patientId: string;
  patientNumber: string;
  patientName: string;
  doctorId: string | null;
  doctorName: string | null;
  dueDate: string;
  reason: string;
  priority: 'normal' | 'high' | 'urgent';
  status: 'due' | 'scheduled' | 'completed' | 'missed' | 'cancelled';
  notes: string;
  createdAt: string;
}

export interface CreateFollowUpRequest {
  patientId: string;
  doctorId: string | null;
  dueDate: string;
  reason: string;
  priority: string;
  notes: string;
}

export interface ClosureDto { id: string; closureDate: string; reason: string; }
export interface AddClosureRequest { closureDate: string; reason: string; }
export interface LeaveDto { id: string; doctorId: string; doctorName: string; leaveDate: string; reason: string; }
export interface AddLeaveRequest { doctorId: string; leaveDate: string; reason: string; }
export interface ReminderDto { id: string; sourceType: 'appointment' | 'follow_up'; patientName: string; patientNumber: string; doctorName: string | null; dueAt: string; status: string; messageHint: string; }

export const PERMISSIONS = {
  dashboardView: 'dashboard.view',
  usersManage: 'users.manage',
  auditView: 'audit.view',
  settingsManage: 'settings.manage',
  patientsView: 'patients.view',
  patientsCreate: 'patients.create',
  appointmentsManage: 'appointments.manage',
  queueManage: 'queue.manage',
  encountersCreate: 'encounters.create',
  encountersFinalize: 'encounters.finalize',
  prescriptionsCreate: 'prescriptions.create',
  prescriptionsFinalize: 'prescriptions.finalize',
  investigationsManage: 'investigations.manage',
  documentsManage: 'documents.manage',
  billingManage: 'billing.manage',
  paymentsReceive: 'payments.receive',
  expensesManage: 'expenses.manage',
  cashManage: 'cash.manage',
  remindersManage: 'reminders.manage',
  templatesManage: 'templates.manage',
  reportsView: 'reports.view',
  reportsExport: 'reports.export',
  reportsFinance: 'reports.finance',
} as const;

export function hasPermission(user: SessionUser | null, permission: string): boolean {
  if (!user) return false;
  return user.isOwner || user.permissions.includes(permission);
}

export interface VitalsDto {
  temperature: string;
  pulse: string;
  bp: string;
  spo2: string;
  weight: string;
  height: string;
  bmi: string;
}

export interface EncounterDto {
  id: string;
  patientId: string;
  patientNumber: string;
  patientName: string;
  appointmentId: string | null;
  doctorId: string | null;
  doctorName: string | null;
  status: 'draft' | 'finalized' | 'amended' | 'voided';
  revision: number;
  chiefComplaint: string;
  history: string;
  examination: string;
  assessment: string;
  diagnosis: string;
  plan: string;
  advice: string;
  notes: string;
  vitals: VitalsDto;
  followUpDate: string | null;
  followUpReason: string;
  finalizedAt: string | null;
  finalizedBy: string | null;
  currentSnapshotId: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface EncounterSnapshotDto {
  id: string;
  encounterId: string;
  version: number;
  kind: 'finalized' | 'amendment';
  reason: string;
  snapshot: EncounterDto;
  createdAt: string;
  authorName: string;
}

export interface SaveEncounterDraftRequest {
  encounterId?: string | null;
  patientId: string;
  appointmentId?: string | null;
  doctorId?: string | null;
  expectedRevision?: number | null;
  chiefComplaint: string;
  history: string;
  examination: string;
  assessment: string;
  diagnosis: string;
  plan: string;
  advice: string;
  notes: string;
  vitals: VitalsDto;
  followUpDate?: string | null;
  followUpReason: string;
}

export interface FinalizeEncounterRequest {
  encounterId: string;
  expectedRevision: number;
  completeAppointment: boolean;
}

export interface AmendEncounterRequest {
  encounterId: string;
  reason: string;
  chiefComplaint: string;
  history: string;
  examination: string;
  assessment: string;
  diagnosis: string;
  plan: string;
  advice: string;
  notes: string;
  vitals: VitalsDto;
  followUpDate?: string | null;
  followUpReason: string;
}


export interface MedicineDto {
  id: string; displayName: string; genericName: string; strength: string; form: string; route: string; defaultInstructions: string; isFavorite: boolean; isActive: boolean; notes: string;
}
export interface MedicineInput {
  id?: string | null; displayName: string; genericName: string; strength: string; form: string; route: string; defaultInstructions: string; isFavorite: boolean; isActive: boolean; notes: string;
}
export interface PrescriptionItemDto {
  id: string; medicineId: string | null; medicineName: string; genericName: string; strength: string; form: string; dose: string; route: string; frequency: string; duration: string; quantity: string; timing: string; instructions: string; sortOrder: number;
}
export interface PrescriptionItemInput {
  medicineId?: string | null; medicineName: string; genericName: string; strength: string; form: string; dose: string; route: string; frequency: string; duration: string; quantity: string; timing: string; instructions: string;
}
export interface SafetyWarningDto { code: string; message: string; medicineName: string; alertText: string; }
export interface PrescriptionDto {
  id: string; encounterId: string; patientId: string; patientNumber: string; patientName: string; doctorId: string | null; doctorName: string | null; status: 'draft'|'finalized'|'amended'|'voided'; revision: number; prescriptionNo: string | null; diagnosisText: string; advice: string; followUpText: string; notes: string; items: PrescriptionItemDto[]; warnings: SafetyWarningDto[]; finalizedAt: string | null; finalizedBy: string | null; currentSnapshotId: string | null; createdAt: string; updatedAt: string;
}
export interface PrescriptionSnapshotDto { id: string; prescriptionId: string; version: number; kind: 'finalized'|'amendment'; reason: string; snapshot: PrescriptionDto; createdAt: string; authorName: string; }
export interface SavePrescriptionDraftRequest { prescriptionId?: string | null; encounterId: string; expectedRevision?: number | null; diagnosisText: string; advice: string; followUpText: string; notes: string; items: PrescriptionItemInput[]; }
export interface FinalizePrescriptionRequest { prescriptionId: string; expectedRevision: number; }
export interface AmendPrescriptionRequest { prescriptionId: string; reason: string; diagnosisText: string; advice: string; followUpText: string; notes: string; items: PrescriptionItemInput[]; }
export interface PrescriptionPrintDto { prescription: PrescriptionDto; clinicName: string; clinicPhone: string; clinicAddress: string; clinicRegistration: string; paperSize: string; footer: string; patientAge: number | null; patientGender: string; encounterDate: string | null; }


export type InvestigationCatalogDto = { id:string; name:string; category:string; code:string; defaultInstruction:string; specimen:string; isActive:boolean };
export type InvestigationItemDto = { id:string; catalogId?:string|null; itemName:string; instruction:string; status:string; sortOrder:number };
export type InvestigationResultDto = { id:string; orderId:string; itemId?:string|null; summary:string; observedAt:string; externalFacility:string; notes:string; abnormalFlag:string; attachmentName:string; attachmentPath:string; receivedAt:string; reviewedAt?:string|null; receivedName?:string|null };
export type InvestigationOrderDto = { id:string; patientId:string; patientName:string; patientNumber:string; encounterId?:string|null; doctorId?:string|null; status:string; clinicalIndication:string; notes:string; orderedAt:string; updatedAt:string; reviewedAt?:string|null; items:InvestigationItemDto[]; results:InvestigationResultDto[] };
export type DocumentTemplateDto = { id:string; name:string; kind:string; body:string; isActive:boolean };
export type ClinicalDocumentDto = { id:string; patientId:string; patientName:string; patientNumber:string; encounterId?:string|null; kind:string; title:string; body:string; status:string; revision:number; createdAt:string; updatedAt:string };
export type ReferralDto = { id:string; patientId:string; patientName:string; patientNumber:string; encounterId?:string|null; referredTo:string; specialty:string; reason:string; urgency:string; summary:string; status:string; createdAt:string };

export function hasInvestigationAccess(session: SessionStatus): boolean {
  return hasPermission(session.user, 'investigations.manage') || hasPermission(session.user, 'documents.manage');
}





export interface ServiceDto { id: string; name: string; category: string; code: string; defaultPriceMinor: number; isActive: boolean; }
export interface ServiceInput { id?: string | null; name: string; category: string; code: string; defaultPriceMinor: number; isActive: boolean; }
export interface InvoiceItemInput { serviceId?: string | null; description: string; quantity: number; unitPriceMinor: number; }
export interface InvoiceItemDto { id: string; serviceId: string | null; description: string; quantity: number; unitPriceMinor: number; lineTotalMinor: number; sortOrder: number; }
export interface InvoiceDto { id: string; invoiceNo: string | null; patientId: string; patientName: string; patientNumber: string; encounterId: string | null; status: 'draft'|'posted'|'void'; notes: string; subtotalMinor: number; discountMinor: number; totalMinor: number; paidMinor: number; dueMinor: number; postedAt: string | null; voidReason: string; createdAt: string; updatedAt: string; items: InvoiceItemDto[]; }
export interface SaveInvoiceDraftRequest { invoiceId?: string | null; patientId: string; encounterId?: string | null; notes: string; discountMinor: number; items: InvoiceItemInput[]; }
export interface PostInvoiceRequest { invoiceId: string; }
export interface VoidInvoiceDraftRequest { invoiceId: string; reason: string; }
export interface PaymentDto { id: string; receiptNo: string | null; patientId: string; patientName: string; patientNumber: string; amountMinor: number; method: string; notes: string; receivedAt: string; status: string; voidReason: string; }
export interface ReceivePaymentRequest { patientId: string; amountMinor: number; method: string; notes: string; invoiceId?: string | null; }

export function canViewBilling(user: SessionUser | null): boolean { return hasPermission(user, PERMISSIONS.billingManage) || hasPermission(user, PERMISSIONS.paymentsReceive); }


export interface ExpenseCategoryDto { id:string; name:string; isActive:boolean; }
export interface ExpenseCategoryInput { id?: string | null; name:string; isActive:boolean; }
export interface ExpenseDto { id:string; categoryId:string; categoryName:string; amountMinor:number; paidAt:string; method:string; payee:string; reference:string; notes:string; status:string; voidReason:string; }
export interface CreateExpenseRequest { categoryId:string; amountMinor:number; paidAt:string; method:string; payee:string; reference:string; notes:string; }
export interface VoidExpenseRequest { expenseId:string; reason:string; }
export interface CashSessionDto { id:string; openedAt:string; openingMinor:number; status:string; closedAt:string|null; countedMinor:number|null; expectedMinor:number|null; varianceMinor:number|null; notes:string; closeReason:string; }
export interface OpenCashSessionRequest { openingMinor:number; notes:string; }
export interface CloseCashSessionRequest { sessionId:string; countedMinor:number; closeReason:string; }
export interface CashSummaryDto { openSession: CashSessionDto | null; postedPaymentsMinor:number; postedExpensesMinor:number; expectedCashMinor:number; }
export function canViewExpenses(user: SessionUser | null): boolean { return hasPermission(user, PERMISSIONS.expensesManage) || hasPermission(user, PERMISSIONS.cashManage); }


export interface WhatsappTemplateDto { id:string; name:string; purpose:string; language:string; body:string; isActive:boolean; isDefault:boolean; }
export interface UpsertTemplateRequest { id?: string | null; name:string; purpose:string; language:string; body:string; isActive:boolean; isDefault:boolean; }
export interface ReminderQueueDto { id:string; sourceType:string; patientId:string; patientName:string; patientNumber:string; phone:string; dueAt:string; status:string; messageHint:string; whatsappConsent:boolean; whatsappOptOut:boolean; }
export interface PreparedMessageDto { reminderId:string; patientId:string; patientName:string; phone:string; message:string; templateId:string|null; waUrl:string; }
export interface CommunicationLogDto { id:string; patientId:string|null; reminderId:string|null; templateId:string|null; phone:string; status:string; reason:string; createdAt:string; }
export function canViewReminders(user: SessionUser | null): boolean { return hasPermission(user, PERMISSIONS.remindersManage) || hasPermission(user, PERMISSIONS.templatesManage); }

export interface ReportRangeDto { from: string; to: string; timezone: string; }
export interface OpsKpisDto { appointments: number; completed: number; cancelled: number; noShow: number; newPatients: number; followupsDue: number; remindersPending: number; }
export interface MoneyKpisDto { postedInvoiceCount: number; invoicedMinor: number; collectedMinor: number; outstandingDueMinor: number; expenseCount: number; expensesMinor: number; operationalNetMinor: number; }
export interface ReportsSummaryDto { schemaVersion: number; generatedAt: string; clinicName: string; range: ReportRangeDto; ops: OpsKpisDto; finance: MoneyKpisDto | null; financeBasis: string; }
export interface ReportRowDto { id: string; date: string; kind: string; reference: string; patient: string; description: string; amountMinor: number; status: string; }
export interface ReportExportDto { filename: string; csv: string; }
export interface PrintSettingsDto { paper: string; marginMm: string; footer: string; }
export interface InvoicePrintSettingsDto { invoice: PrintSettingsDto; receipt: PrintSettingsDto; }
export interface BackupSettingsDto { destinationDir: string; autoOnClose: boolean; retentionCount: number; intervalMinutes: number; }
export interface BackupHistoryDto { id: string; kind: string; status: string; destinationPath: string; packageName: string; checksumSha256: string; bytesTotal: number; schemaVersion: number; appVersion: string; createdAt: string; createdBy: string | null; verifiedAt: string | null; errorMessage: string | null; }
export interface BackupOperationResultDto { backup: BackupHistoryDto; verified: boolean; message: string; }
export interface SupportBundleResultDto { path: string; message: string; }

export interface UpdateSettingsDto {
  channel: string;
  autoCheck: boolean;
  intervalHours: number;
  checkOnStartup: boolean;
  endpointBase: string;
}

export interface AvailableUpdateDto {
  version: string;
  notes: string | null;
  publishedAt: string | null;
  currentVersion: string;
}

export interface UpdateHistoryDto {
  id: string;
  checkedAt: string;
  channel: string;
  result: string;
  fromVersion: string;
  toVersion: string | null;
  releaseNotes: string | null;
  errorCode: string | null;
  errorMessage: string | null;
}

export interface UpdateStatusDto {
  currentVersion: string;
  channel: string;
  autoCheck: boolean;
  intervalHours: number;
  checkOnStartup: boolean;
  endpointBase: string;
  lastCheckedAt: string | null;
  lastResult: string | null;
  lastError: string | null;
  available: AvailableUpdateDto | null;
  downloaded: boolean;
  downloadedBytes: number;
  activeOperations: string[];
  history: UpdateHistoryDto[];
}

export interface UpdateInstallResultDto { message: string; }

export interface DiagnosticsInfoDto {
  schemaVersion: number;
  correlationId: string;
  logDir: string;
  dbPath: string;
  restorePending: boolean;
}

export interface LicenseStatusDto {
  state: string;
  productId: string;
  installationId: string;
  deviceHash: string;
  requestCode: string;
  customerName?: string | null;
  licenseId?: string | null;
  issuedAt?: string | null;
  validFrom?: string | null;
  expiresAt?: string | null;
  issuerId?: string | null;
  note?: string | null;
  lastError?: string | null;
  canWrite: boolean;
  message: string;
}

export function canViewReports(user: SessionUser | null): boolean { return hasPermission(user, PERMISSIONS.dashboardView) || hasPermission(user, 'reports.view') || hasPermission(user, 'reports.finance'); }


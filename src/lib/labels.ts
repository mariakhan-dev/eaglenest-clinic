import { translate, type Locale, type TranslationKey } from './i18n';

const STATUS_KEYS: Record<string, TranslationKey> = {
  draft: 'status.draft',
  finalized: 'status.finalized',
  amended: 'status.amended',
  posted: 'status.posted',
  void: 'status.void',
  completed: 'status.completed',
  cancelled: 'status.cancelled',
  no_show: 'status.no_show',
  waiting: 'status.waiting',
  in_progress: 'status.in_progress',
  skipped: 'status.skipped',
  prepared: 'status.prepared',
  opened: 'status.opened',
  manually_sent: 'status.manually_sent',
  failed: 'status.failed',
  pending: 'status.pending',
  scheduled: 'status.scheduled',
  sent: 'status.sent',
  expired: 'status.expired',
  overdue: 'status.overdue',
  due: 'status.due',
  missed: 'status.missed',
  on_leave: 'status.on_leave',
  reviewed: 'status.reviewed',
  ordered: 'status.ordered',
  active: 'status.active',
  inactive: 'status.inactive',
};

const METHOD_KEYS: Record<string, TranslationKey> = {
  cash: 'billing.method.cash',
  bank: 'billing.method.bank',
  card: 'billing.method.card',
  other: 'billing.method.other',
};

const ALERT_KIND_KEYS: Record<string, TranslationKey> = {
  allergy: 'patients.allergy',
  condition: 'patients.condition',
  warning: 'patients.warning',
};

/** Localized label for a machine status (draft/posted/...); falls back to the raw value. */
export function statusLabel(locale: Locale, raw: string | null | undefined): string {
  if (!raw) return translate(locale, 'common.none');
  const key = STATUS_KEYS[raw];
  return key ? translate(locale, key) : raw.replace(/_/g, ' ');
}

/** Localized payment/expense method (cash/bank/card/other). */
export function methodLabel(locale: Locale, raw: string | null | undefined): string {
  if (!raw) return translate(locale, 'common.none');
  const key = METHOD_KEYS[raw];
  return key ? translate(locale, key) : raw;
}

/** Localized patient alert kind (allergy/condition/warning). */
export function alertKindLabel(locale: Locale, raw: string | null | undefined): string {
  if (!raw) return translate(locale, 'common.none');
  const key = ALERT_KIND_KEYS[raw];
  return key ? translate(locale, key) : raw;
}

const GENDER_KEYS: Record<string, TranslationKey> = {
  male: 'patients.male',
  female: 'patients.female',
  other: 'patients.other',
  unknown: 'patients.unknown',
};

const PRIORITY_KEYS: Record<string, TranslationKey> = {
  low: 'followups.normal',
  normal: 'followups.normal',
  high: 'followups.high',
  urgent: 'followups.urgent',
};

const DOC_KIND_KEYS: Record<string, TranslationKey> = {
  referral: 'investigations.kind.referral',
  certificate: 'investigations.kind.certificate',
  visit_summary: 'investigations.kind.visit_summary',
  instruction: 'investigations.kind.instruction',
  custom: 'investigations.kind.custom',
};

const BACKUP_KIND_KEYS: Record<string, TranslationKey> = {
  manual: 'backup.kind.manual',
  scheduled: 'backup.kind.scheduled',
  pre_update: 'backup.kind.pre_update',
  pre_migration: 'backup.kind.pre_migration',
  on_close: 'backup.kind.on_close',
};

const UPDATE_RESULT_KEYS: Record<string, TranslationKey> = {
  no_update: 'updates.result.no_update',
  available: 'updates.result.available',
  downloaded: 'updates.result.downloaded',
  installing: 'updates.result.installing',
  installed: 'updates.result.installed',
  failed: 'updates.result.failed',
  offline: 'updates.result.offline',
};

const UPDATE_CHANNEL_KEYS: Record<string, TranslationKey> = {
  stable: 'updates.channelValue.stable',
  beta: 'updates.channelValue.beta',
};

const ROLE_KEYS: Record<string, TranslationKey> = {
  owner: 'roles.owner',
  administrator: 'roles.administrator',
  doctor: 'roles.doctor',
  receptionist: 'roles.receptionist',
  nurse: 'roles.nurse',
  accountant: 'roles.accountant',
  pharmacist: 'roles.pharmacist',
  viewer: 'roles.viewer',
};

/** Localized system role label; accepts a role key or its seeded English name. */
export function roleLabel(locale: Locale, raw: string | null | undefined): string {
  if (!raw) return translate(locale, 'common.none');
  const normalized = raw.trim().toLowerCase();
  const key = ROLE_KEYS[normalized] ?? ROLE_KEYS[normalized.replace(/\s*\/.*$/, '')];
  return key ? translate(locale, key) : raw;
}

/** Localized backup kind (manual/scheduled). */
export function backupKindLabel(locale: Locale, raw: string | null | undefined): string {
  if (!raw) return translate(locale, 'common.none');
  const key = BACKUP_KIND_KEYS[raw];
  return key ? translate(locale, key) : raw;
}

/** Localized follow-up priority (normal/high/urgent). */
export function priorityLabel(locale: Locale, raw: string | null | undefined): string {
  if (!raw) return translate(locale, 'common.none');
  const key = PRIORITY_KEYS[raw];
  return key ? translate(locale, key) : raw;
}

/** Localized clinical document kind (referral/certificate/...). */
export function docKindLabel(locale: Locale, raw: string | null | undefined): string {
  if (!raw) return translate(locale, 'common.none');
  const key = DOC_KIND_KEYS[raw];
  return key ? translate(locale, key) : raw.replace(/_/g, ' ');
}

/** Localized patient sex value (male/female/other/unknown). */
export function genderLabel(locale: Locale, raw: string | null | undefined): string {
  if (!raw) return translate(locale, 'common.none');
  const key = GENDER_KEYS[raw];
  return key ? translate(locale, key) : raw;
}

/** Localized update check/install result (no_update/available/...). */
export function updateResultLabel(locale: Locale, raw: string | null | undefined): string {
  if (!raw) return translate(locale, 'common.none');
  const key = UPDATE_RESULT_KEYS[raw];
  return key ? translate(locale, key) : raw.replace(/_/g, ' ');
}

/** Localized update channel (stable/beta). */
export function updateChannelLabel(locale: Locale, raw: string | null | undefined): string {
  if (!raw) return translate(locale, 'common.none');
  const key = UPDATE_CHANNEL_KEYS[raw];
  return key ? translate(locale, key) : raw;
}

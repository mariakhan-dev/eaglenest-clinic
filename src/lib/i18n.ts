export type Locale = 'en' | 'ur';

export const DEFAULT_LOCALE: Locale = 'en';
export const TIME_ZONE = 'Asia/Karachi';
export const CURRENCY = 'PKR';
export const DATE_FORMAT = 'DD/MM/YYYY';
export const PHONE_COUNTRY_CODE = '+92';

const dictionaries = {
  en: {
    'app.name': 'EagleNest Clinic',
    'app.subtitle': 'Offline-first clinic management',
    'nav.dashboard': 'Dashboard',
    'nav.patients': 'Patients',
    'nav.appointments': 'Appointments',
    'nav.queue': 'Queue',
    'nav.encounters': 'Encounters',
    'nav.prescriptions': 'Prescriptions',
    'nav.billing': 'Billing',
    'nav.reports': 'Reports',
    'nav.settings': 'Settings',
    'nav.backup': 'Backup',
    'nav.help': 'Help',
    'nav.phase2': 'Phase 2+',
    'common.loading': 'Loading…',
    'common.retry': 'Retry',
    'common.english': 'English',
    'common.urdu': 'اردو',
    'common.offlineCapable': 'Works without internet',
    'common.phaseScaffold': 'Phase 1 scaffold',
    'dashboard.title': 'Foundation check',
    'dashboard.subtitle':
      'The shell, typed Rust gateway, SQLite migrations, and locale defaults are wired. Business modules arrive in later phases.',
    'dashboard.health': 'Runtime health',
    'dashboard.appInfo': 'Application',
    'dashboard.error': 'Command failed',
    'dashboard.errorCode': 'Error code',
    'dashboard.correlation': 'Correlation',
    'dashboard.checklist': 'Scaffold checklist',
    'dashboard.check.typedIpc': 'Typed invoke gateway + safe errors',
    'dashboard.check.database': 'SQLite WAL + ordered migrations',
    'dashboard.check.locale': 'English/Urdu, Asia/Karachi, PKR, DD/MM/YYYY',
    'dashboard.check.capabilities': 'Least-privilege Tauri capabilities',
    'dashboard.check.logging': 'Local redacted logging foundation',
    'health.status': 'Status',
    'health.database': 'Database',
    'health.schema': 'DB schema',
    'health.migrations': 'Migrations',
    'health.integrity': 'Integrity',
    'health.journal': 'Journal mode',
    'health.foreignKeys': 'Foreign keys',
    'health.busyTimeout': 'Busy timeout',
    'health.version': 'Version',
    'error.fatalTitle': 'Something went wrong',
    'error.fatalBody':
      'The screen could not be displayed. Your data is stored locally and is safe. Please try again.',
  },
  ur: {
    'app.name': 'ایگل نیسٹ کلینک',
    'app.subtitle': 'آف لائن کلینک مینجمنٹ',
    'nav.dashboard': 'ڈیش بورڈ',
    'nav.patients': 'مریض',
    'nav.appointments': 'ملاقاتیں',
    'nav.queue': 'قطار',
    'nav.encounters': 'معائنے',
    'nav.prescriptions': 'نسخے',
    'nav.billing': 'بلنگ',
    'nav.reports': 'رپورٹس',
    'nav.settings': 'ترتیبات',
    'nav.backup': 'بیک اپ',
    'nav.help': 'مدد',
    'nav.phase2': 'مرحلہ 2+',
    'common.loading': 'لوڈ ہو رہا ہے…',
    'common.retry': 'دوبارہ کوشش',
    'common.english': 'English',
    'common.urdu': 'اردو',
    'common.offlineCapable': 'انٹرنیٹ کے بغیر بھی کام کرتا ہے',
    'common.phaseScaffold': 'مرحلہ 1 کی بنیاد',
    'dashboard.title': 'بنیاد کی جانچ',
    'dashboard.subtitle':
      'ایپلی کیشن ڈھانچہ، ٹائپ شدہ Rust گیٹ وے، SQLite مائیگریشنز اور لوکل ترتیبات تیار ہیں۔ کاروباری ماڈیول بعد کے مراحل میں آئیں گے۔',
    'dashboard.health': 'رن ٹائم صحت',
    'dashboard.appInfo': 'ایپلی کیشن',
    'dashboard.error': 'کمانڈ ناکام',
    'dashboard.errorCode': 'خرابی کا کوڈ',
    'dashboard.correlation': 'کارسلیشن',
    'dashboard.checklist': 'بنیاد کی فہرست',
    'dashboard.check.typedIpc': 'ٹائپ شدہ انووک گیٹ وے اور محفوظ غلطیاں',
    'dashboard.check.database': 'SQLite WAL اور ترتیب شدہ مائیگریشنز',
    'dashboard.check.locale': 'انگریزی/اردو، Asia/Karachi، PKR، DD/MM/YYYY',
    'dashboard.check.capabilities': 'کم سے کم Tauri اجازتیں',
    'dashboard.check.logging': 'مقامی محفوظ لاگنگ کی بنیاد',
    'health.status': 'حالت',
    'health.database': 'ڈیٹا بیس',
    'health.schema': 'ڈیٹا بیس اسکیما',
    'health.migrations': 'مائیگریشنز',
    'health.integrity': 'درستگی',
    'health.journal': 'جرنل موڈ',
    'health.foreignKeys': 'فارن کیز',
    'health.busyTimeout': 'بزی ٹائم آؤٹ',
    'health.version': 'ورژن',
    'error.fatalTitle': 'کچھ غلط ہو گیا',
    'error.fatalBody':
      'اسکرین دکھائی نہیں جا سکی۔ آپ کا ڈیٹا مقامی طور پر محفوظ ہے۔ براہ کرم دوبارہ کوشش کریں۔',
  },
} as const;

export type TranslationKey = keyof (typeof dictionaries)['en'];

export function translate(locale: Locale, key: TranslationKey): string {
  return dictionaries[locale][key] ?? dictionaries.en[key];
}

export function isRtl(locale: Locale): boolean {
  return locale === 'ur';
}

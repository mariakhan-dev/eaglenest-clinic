import { CURRENCY, DATE_FORMAT, PHONE_COUNTRY_CODE, TIME_ZONE } from './i18n';

const dateFormatter = new Intl.DateTimeFormat('en-GB', {
  timeZone: TIME_ZONE,
  day: '2-digit',
  month: '2-digit',
  year: 'numeric',
});

const timeFormatter = new Intl.DateTimeFormat('en-US', {
  timeZone: TIME_ZONE,
  hour: '2-digit',
  minute: '2-digit',
  hour12: true,
});

const numberFormatter = new Intl.NumberFormat('en-PK', {
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
});

/**
 * Money crosses the command boundary as integer minor units (paisa).
 * Never convert to a float for storage or arithmetic.
 */
export function formatMoneyMinor(minorUnits: number): string {
  if (!Number.isFinite(minorUnits)) return `${CURRENCY} —`;
  const sign = minorUnits < 0 ? '-' : '';
  return `${sign}${CURRENCY} ${numberFormatter.format(Math.abs(minorUnits) / 100)}`;
}

export function formatDate(iso: string): string {
  const value = new Date(iso);
  if (Number.isNaN(value.getTime())) return '—';
  return dateFormatter.format(value);
}

export function formatTime(iso: string): string {
  const value = new Date(iso);
  if (Number.isNaN(value.getTime())) return '—';
  return timeFormatter.format(value);
}

/**
 * Display-only phone formatting. Normalization and validation stay in Rust;
 * this function must never be used to decide whether a number is valid.
 */
export function formatPhoneE164(phone: string): string {
  const digits = phone.replace(/\D/g, '');
  const countryDigits = PHONE_COUNTRY_CODE.replace(/\D/g, '');
  if (phone.startsWith(PHONE_COUNTRY_CODE) && digits.length === countryDigits.length + 10) {
    const local = digits.slice(countryDigits.length);
    return `${PHONE_COUNTRY_CODE} ${local.slice(0, 3)} ${local.slice(3)}`;
  }
  return phone;
}

export const DATE_PATTERN = DATE_FORMAT;

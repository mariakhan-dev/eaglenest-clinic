import { describe, expect, it } from 'vitest';
import { formatDate, formatMoneyMinor, formatPhoneE164, formatTime } from './format';

describe('formatMoneyMinor', () => {
  it('formats integer paisa as PKR with two decimals', () => {
    expect(formatMoneyMinor(123456)).toBe('PKR 1,234.56');
    expect(formatMoneyMinor(5)).toBe('PKR 0.05');
  });

  it('keeps the sign outside the currency symbol', () => {
    expect(formatMoneyMinor(-150)).toBe('-PKR 1.50');
  });

  it('is safe for non-finite input', () => {
    expect(formatMoneyMinor(Number.NaN)).toBe('PKR —');
  });
});

describe('date and time formatting', () => {
  it('uses DD/MM/YYYY in Asia/Karachi', () => {
    // 2026-12-04T19:30:00Z is 2026-12-05 00:30 in Karachi.
    expect(formatDate('2026-12-04T19:30:00Z')).toBe('05/12/2026');
  });

  it('formats 12-hour local time', () => {
    expect(formatTime('2026-12-04T19:30:00Z')).toMatch(/^12:30\s?AM$/);
  });

  it('returns a placeholder for invalid dates', () => {
    expect(formatDate('not-a-date')).toBe('—');
  });
});

describe('formatPhoneE164', () => {
  it('groups a normalized Pakistani mobile number for display', () => {
    expect(formatPhoneE164('+923001234567')).toBe('+92 300 1234567');
  });

  it('leaves unrecognized input untouched', () => {
    expect(formatPhoneE164('03001234567')).toBe('03001234567');
  });
});

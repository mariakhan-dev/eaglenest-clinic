import { describe, expect, it } from 'vitest';
import {
  alertKindLabel,
  backupKindLabel,
  docKindLabel,
  genderLabel,
  methodLabel,
  priorityLabel,
  roleLabel,
  statusLabel,
} from './labels';

describe('localized machine labels', () => {
  it('uses English labels on the English screen', () => {
    expect(statusLabel('en', 'draft')).toBe('Draft');
    expect(statusLabel('en', 'posted')).toBe('Posted');
    expect(methodLabel('en', 'cash')).toBe('Cash');
    expect(alertKindLabel('en', 'allergy')).toBe('Allergy');
    expect(genderLabel('en', 'female')).toBe('Female');
    expect(roleLabel('en', 'owner')).toBe('Owner');
    expect(roleLabel('en', 'Nurse / Assistant')).toBe('Nurse / Assistant');
    expect(priorityLabel('en', 'urgent')).toBe('Urgent');
    expect(docKindLabel('en', 'visit_summary')).toBe('Visit summary');
    expect(backupKindLabel('en', 'scheduled')).toBe('Scheduled');
  });

  it('uses real Urdu labels on the Urdu screen', () => {
    expect(statusLabel('ur', 'draft')).toBe('ڈرافٹ');
    expect(statusLabel('ur', 'finalized')).toBe('حتمی');
    expect(methodLabel('ur', 'cash')).toBe('نقد');
    expect(alertKindLabel('ur', 'allergy')).toBe('الرجی');
    expect(genderLabel('ur', 'female')).toBe('خاتون');
    expect(roleLabel('ur', 'doctor')).toBe('ڈاکٹر');
    expect(roleLabel('ur', 'Nurse / Assistant')).toBe('نرس / معاون');
    expect(priorityLabel('ur', 'urgent')).toBe('فوری');
    expect(docKindLabel('ur', 'referral')).toBe('ریفرل');
    expect(backupKindLabel('ur', 'manual')).toBe('دستی');
  });

  it('falls back safely for empty or unknown values', () => {
    expect(statusLabel('en', null)).toBe('—');
    expect(statusLabel('en', 'custom_state')).toBe('custom state');
    expect(roleLabel('en', 'custom')).toBe('custom');
  });
});

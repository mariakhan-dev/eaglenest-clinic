import { describe, expect, it } from 'vitest';
import { isRtl, translate } from './i18n';

describe('i18n', () => {
  it('translates English and Urdu keys from the same dictionary', () => {
    expect(translate('en', 'nav.patients')).toBe('Patients');
    expect(translate('ur', 'nav.patients')).toBe('مریض');
  });

  it('marks Urdu as right-to-left', () => {
    expect(isRtl('ur')).toBe(true);
    expect(isRtl('en')).toBe(false);
  });

  it('keeps English punctuation intact (no Windows-1252 mojibake)', () => {
    expect(translate('en', 'common.none')).toBe('—');
    expect(translate('en', 'common.saving')).toBe('Saving…');
    expect(translate('en', 'common.creating')).toBe('Creating…');
    expect(translate('en', 'help.safety3')).toContain('app’s');
    expect(translate('en', 'help.backupBody')).toContain('→');
    for (const key of ['common.none', 'common.saving', 'common.creating', 'help.backupBody'] as const) {
      const value = translate('en', key);
      expect(value).not.toContain('â€');
      expect(value).not.toContain('\uFFFD');
    }
  });
});

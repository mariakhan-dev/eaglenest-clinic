import { describe, expect, it } from 'vitest';
import { isRtl, translate } from './i18n';

describe('i18n', () => {
  it('translates English and Urdu keys from the same dictionary', () => {
    expect(translate('en', 'nav.patients')).toBe('Patients');
    expect(translate('ur', 'nav.patients')).toBe('Ù…Ø±ÛŒØ¶');
  });

  it('marks Urdu as right-to-left', () => {
    expect(isRtl('ur')).toBe(true);
    expect(isRtl('en')).toBe(false);
  });
});




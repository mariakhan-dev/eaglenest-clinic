import { describe, expect, it } from 'vitest';
import { AppCommandError, isCommandErrorPayload } from './errors';

describe('AppCommandError', () => {
  it('builds a safe error from a Rust payload', () => {
    const error = AppCommandError.from({
      schemaVersion: 1,
      code: 'DATABASE_UNAVAILABLE',
      message: 'The local database is not ready.',
      retryable: true,
      correlationId: 'cor-42',
    });

    expect(error.code).toBe('DATABASE_UNAVAILABLE');
    expect(error.retryable).toBe(true);
    expect(error.correlationId).toBe('cor-42');
    expect(error.message).toBe('The local database is not ready.');
  });

  it('replaces unknown failures with a safe fallback', () => {
    const error = AppCommandError.from(new Error('raw internal detail'));

    expect(error.code).toBe('UNEXPECTED_UI_ERROR');
    expect(error.message).not.toContain('raw internal detail');
    expect(error.correlationId).toBe('ui-unknown');
  });

  it('returns the same instance when already normalized', () => {
    const original = AppCommandError.from({
      schemaVersion: 1,
      code: 'X',
      message: 'x',
      retryable: false,
      correlationId: 'cor-1',
    });
    expect(AppCommandError.from(original)).toBe(original);
  });

  it('validates payload shape without trusting extra fields', () => {
    expect(isCommandErrorPayload({ code: 'A', message: 'b', retryable: true, correlationId: 'c' })).toBe(true);
    expect(isCommandErrorPayload({ code: 'A' })).toBe(false);
    expect(isCommandErrorPayload(null)).toBe(false);
  });
});

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { AppCommandError } from './errors';

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke: invokeMock }));

import { invokeCommand } from './invoke';

describe('invokeCommand', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('forwards the command and arguments', async () => {
    invokeMock.mockResolvedValue({ ok: true });

    const result = await invokeCommand<{ ok: boolean }>('app_health', { probe: 1 });

    expect(result).toEqual({ ok: true });
    expect(invokeMock).toHaveBeenCalledWith('app_health', { probe: 1 });
  });

  it('normalizes a Rust error payload into AppCommandError', async () => {
    invokeMock.mockRejectedValue({
      schemaVersion: 1,
      code: 'DATABASE_UNAVAILABLE',
      message: 'The local database is not ready.',
      retryable: true,
      correlationId: 'cor-9',
    });

    await expect(invokeCommand('app_health')).rejects.toMatchObject({
      name: 'AppCommandError',
      code: 'DATABASE_UNAVAILABLE',
      correlationId: 'cor-9',
      retryable: true,
    });
  });

  it('never leaks a raw rejected value', async () => {
    invokeMock.mockRejectedValue(new Error('raw SQL detail'));

    await expect(invokeCommand('app_health')).rejects.toBeInstanceOf(AppCommandError);
    await expect(invokeCommand('app_health')).rejects.toMatchObject({
      code: 'UNEXPECTED_UI_ERROR',
    });
  });
});

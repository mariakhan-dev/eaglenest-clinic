import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { App } from './App';
import type { HealthSnapshot } from '../lib/contracts';
import { invokeCommand } from '../lib/invoke';

vi.mock('../lib/invoke', () => ({ invokeCommand: vi.fn() }));

const mockedInvoke = vi.mocked(invokeCommand);

const health: HealthSnapshot = {
  schemaVersion: 1,
  correlationId: 'cor-test',
  sessionId: 'session-test',
  status: 'ok',
  appVersion: '0.1.0',
  startedAt: '2026-12-04T00:00:00.000Z',
  targetOs: 'windows',
  database: {
    ready: true,
    schema: 1,
    migrationsApplied: 1,
    integrity: 'ok',
    journalMode: 'wal',
    foreignKeys: true,
    busyTimeoutMs: 5000,
  },
};

describe('App shell', () => {
  beforeEach(() => {
    mockedInvoke.mockReset();
    mockedInvoke.mockResolvedValue(health);
  });

  it('renders live runtime health from the typed command', async () => {
    render(<App />);

    expect(await screen.findByText('Foundation check')).toBeInTheDocument();
    expect(mockedInvoke).toHaveBeenCalledWith('app_health');
    expect(screen.getByText('ready')).toBeInTheDocument();
    expect(screen.getByText('wal')).toBeInTheDocument();
    expect(screen.getByText(/cor-test/)).toBeInTheDocument();
  });

  it('switches to Urdu and applies RTL', async () => {
    render(<App />);
    await screen.findByText('Foundation check');

    fireEvent.click(screen.getByRole('button', { name: 'اردو' }));

    await waitFor(() => expect(document.documentElement.dir).toBe('rtl'));
    expect(document.documentElement.lang).toBe('ur');
    expect(screen.getByText('بنیاد کی جانچ')).toBeInTheDocument();
  });

  it('shows a safe error with correlation id when the command fails', async () => {
    mockedInvoke.mockRejectedValue({
      schemaVersion: 1,
      code: 'DATABASE_UNAVAILABLE',
      message: 'The local database is not ready.',
      retryable: true,
      correlationId: 'cor-fail',
    });

    render(<App />);

    expect(await screen.findByText('The local database is not ready.')).toBeInTheDocument();
    expect(screen.getByText('DATABASE_UNAVAILABLE')).toBeInTheDocument();
    expect(screen.getByText('cor-fail')).toBeInTheDocument();
    expect(screen.queryByText('Foundation check')).toBeInTheDocument();
    expect(screen.getByText('Works without internet')).toBeInTheDocument();
    expect(screen.queryByText('Local database ready')).not.toBeInTheDocument();
  });
});

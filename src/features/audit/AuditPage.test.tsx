import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { AuditDto } from '../../lib/contracts';
import { invokeCommand } from '../../lib/invoke';
import { AuditPage } from './AuditPage';

vi.mock('../../lib/invoke', () => ({ invokeCommand: vi.fn() }));

const mockedInvoke = vi.mocked(invokeCommand);

const entry: AuditDto = {
  id: 'audit-1',
  occurredAt: '2026-12-05T09:00:00.000Z',
  actorUserId: 'user-owner',
  actorName: 'Dr Ayesha Khan',
  action: 'auth.login',
  targetType: 'user',
  targetId: 'user-owner',
  outcome: 'success',
  summary: 'Signed in.',
  correlationId: 'cor-audit',
};

describe('AuditPage', () => {
  beforeEach(() => {
    mockedInvoke.mockReset();
  });

  it('renders append-only audit rows from the backend', async () => {
    mockedInvoke.mockResolvedValue([entry]);

    render(<AuditPage locale="en" />);

    expect(await screen.findByText('Signed in.')).toBeInTheDocument();
    expect(screen.getByText('auth.login')).toBeInTheDocument();
    expect(screen.getByText('Success', { selector: '.badge' })).toBeInTheDocument();
    expect(screen.getByText('cor-audit')).toBeInTheDocument();
  });

  it('sends search and outcome filters to the command', async () => {
    mockedInvoke.mockResolvedValue([entry]);
    render(<AuditPage locale="en" />);
    await screen.findByText('Signed in.');

    fireEvent.change(screen.getByLabelText('Search'), {
      target: { value: 'login' },
    });
    fireEvent.change(screen.getByLabelText('Outcome'), {
      target: { value: 'failure' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Filter' }));

    await waitFor(() =>
      expect(mockedInvoke).toHaveBeenLastCalledWith('list_audit', {
        search: 'login',
        outcome: 'failure',
        limit: 100,
      }),
    );
  });

  it('shows an empty state when no rows match', async () => {
    mockedInvoke.mockResolvedValue([]);

    render(<AuditPage locale="en" />);

    expect(await screen.findByText('No matching audit events.')).toBeInTheDocument();
  });
});

import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { App } from './App';
import type {
  DashboardSummary,
  SessionResult,
  SessionStatus,
  SessionUser,
  SetupStatus,
} from '../lib/contracts';
import { invokeCommand } from '../lib/invoke';

vi.mock('../lib/invoke', () => ({ invokeCommand: vi.fn() }));

const mockedInvoke = vi.mocked(invokeCommand);

const owner: SessionUser = {
  id: 'user-owner',
  username: 'owner',
  displayName: 'Dr Maria Khan',
  roleKey: 'owner',
  roleName: 'Owner',
  isOwner: true,
  permissions: ['dashboard.view', 'users.manage', 'audit.view', 'settings.manage'],
};

const sessionResult: SessionResult = {
  schemaVersion: 1,
  session: owner,
  inactivityMinutes: 15,
};

const summary: DashboardSummary = {
  schemaVersion: 1,
  clinicName: 'EagleNest Clinic',
  appVersion: '0.1.0',
  dbSchema: 2,
  userCount: 3,
  activeUserCount: 2,
  ownerCount: 1,
  auditTotal: 12,
  auditLast24h: 4,
  unreviewedInvestigations: 0,
  setupCompletedAt: '2026-12-04T10:00:00.000Z',
  user: owner,
  recentAudit: [
    {
      id: 'audit-1',
      occurredAt: '2026-12-05T09:00:00.000Z',
      actorUserId: owner.id,
      actorName: owner.displayName,
      action: 'auth.login',
      targetType: 'user',
      targetId: owner.id,
      outcome: 'success',
      summary: 'Signed in.',
      correlationId: 'cor-audit',
    },
  ],
};

const signedOutStatus: SessionStatus = {
  schemaVersion: 1,
  authenticated: false,
  locked: false,
  user: null,
  inactivityMinutes: 15,
};

const setupCompleteStatus: SetupStatus = {
  schemaVersion: 1,
  needsSetup: false,
  completedAt: '2026-12-04T10:00:00.000Z',
  clinicName: 'EagleNest Clinic',
  userCount: 1,
};

function mockCommands(handlers: Record<string, (args?: Record<string, unknown>) => unknown>) {
  mockedInvoke.mockImplementation(((command: string, args?: Record<string, unknown>) => {
    const handler = handlers[command];
    if (!handler) return Promise.reject(new Error(`unexpected command: ${command}`));
    try {
      return Promise.resolve(handler(args));
    } catch (error) {
      return Promise.reject(error);
    }
  }) as never);
}

describe('App flows', () => {
  beforeEach(() => {
    mockedInvoke.mockReset();
    window.location.hash = '#/dashboard';
  });

  it('runs first-run setup before showing the shell', async () => {
    let completeSetupArgs: Record<string, unknown> | undefined;
    mockCommands({
      session_status: () => signedOutStatus,
      setup_status: () => ({
        schemaVersion: 1,
        needsSetup: true,
        completedAt: null,
        clinicName: null,
        userCount: 0,
      } satisfies SetupStatus),
      complete_setup: (args) => {
        completeSetupArgs = args;
        return sessionResult;
      },
      dashboard_summary: () => summary,
    });

    render(<App />);

    expect(await screen.findByText('Set up this clinic')).toBeInTheDocument();

    fireEvent.change(screen.getByLabelText('Clinic name'), {
      target: { value: 'EagleNest Clinic' },
    });
    fireEvent.change(screen.getByLabelText('Owner full name'), {
      target: { value: 'Dr Maria Khan' },
    });
    fireEvent.change(screen.getByLabelText('Username'), { target: { value: 'owner' } });
    fireEvent.change(screen.getByLabelText('Password'), {
      target: { value: 'Clinic2026!' },
    });
    fireEvent.change(screen.getByLabelText('Confirm password'), {
      target: { value: 'Clinic2026!' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Create clinic' }));

    expect(await screen.findByText('Clinic overview')).toBeInTheDocument();
    expect(completeSetupArgs).toMatchObject({
      request: { clinicName: 'EagleNest Clinic', username: 'owner' },
    });
    await waitFor(() => expect(mockedInvoke).toHaveBeenCalledWith('dashboard_summary'));
  });

  it('signs in with a real account and renders live totals', async () => {
    let loginArgs: Record<string, unknown> | undefined;
    mockCommands({
      session_status: () => signedOutStatus,
      setup_status: () => setupCompleteStatus,
      login: (args) => {
        loginArgs = args;
        return sessionResult;
      },
      dashboard_summary: () => summary,
    });

    render(<App />);

    expect(await screen.findByRole('heading', { name: 'Sign in' })).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('Username'), { target: { value: 'owner' } });
    fireEvent.change(screen.getByLabelText('Password'), {
      target: { value: 'Clinic2026!' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Sign in' }));

    expect(await screen.findByText('Clinic overview')).toBeInTheDocument();
    expect(loginArgs).toEqual({ username: 'owner', password: 'Clinic2026!' });
    expect(await screen.findByText('Signed in.')).toBeInTheDocument();
    expect(screen.getByText('3')).toBeInTheDocument();
  });

  it('shows a safe login failure with a correlation id', async () => {
    mockCommands({
      session_status: () => signedOutStatus,
      setup_status: () => setupCompleteStatus,
      login: () => {
        throw {
          schemaVersion: 1,
          code: 'AUTH_INVALID_CREDENTIALS',
          message: 'Incorrect username or password.',
          retryable: false,
          correlationId: 'cor-login-fail',
        };
      },
    });

    render(<App />);
    await screen.findByRole('heading', { name: 'Sign in' });

    fireEvent.change(screen.getByLabelText('Username'), { target: { value: 'owner' } });
    fireEvent.change(screen.getByLabelText('Password'), { target: { value: 'wrong' } });
    fireEvent.click(screen.getByRole('button', { name: 'Sign in' }));

    expect(await screen.findByText('Incorrect username or password.')).toBeInTheDocument();
    expect(screen.getByText('cor-login-fail')).toBeInTheDocument();
  });

  it('requires the password to unlock an inactive session', async () => {
    mockCommands({
      session_status: () => ({
        schemaVersion: 1,
        authenticated: true,
        locked: true,
        user: owner,
        inactivityMinutes: 15,
      } satisfies SessionStatus),
      unlock_session: () => sessionResult,
      dashboard_summary: () => summary,
    });

    render(<App />);

    expect(await screen.findByText('Clinic is locked')).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('Password'), {
      target: { value: 'Clinic2026!' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Unlock' }));

    expect(await screen.findByText('Clinic overview')).toBeInTheDocument();
    expect(mockedInvoke).toHaveBeenCalledWith('unlock_session', {
      password: 'Clinic2026!',
    });
  });

  it('hides admin pages from a receptionist without permission', async () => {
    const receptionist: SessionUser = {
      ...owner,
      id: 'user-reception',
      username: 'front.desk',
      displayName: 'Front Desk',
      roleKey: 'receptionist',
      roleName: 'Receptionist',
      isOwner: false,
      permissions: ['dashboard.view', 'patients.view'],
    };

    mockCommands({
      session_status: () => ({
        schemaVersion: 1,
        authenticated: true,
        locked: false,
        user: receptionist,
        inactivityMinutes: 15,
      } satisfies SessionStatus),
      dashboard_summary: () => ({ ...summary, user: receptionist }),
    });

    render(<App />);

    expect(await screen.findByText('Clinic overview')).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Users & roles' })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Audit log' })).not.toBeInTheDocument();
    expect(mockedInvoke).not.toHaveBeenCalledWith('list_users');
  });

  it('offers a keyboard skip link to the main content landmark', async () => {
    mockCommands({
      session_status: () => ({
        schemaVersion: 1,
        authenticated: true,
        locked: false,
        user: owner,
        inactivityMinutes: 15,
      } satisfies SessionStatus),
      dashboard_summary: () => summary,
    });

    render(<App />);
    await screen.findByText('Clinic overview');

    const skip = screen.getByRole('link', { name: 'Skip to main content' });
    expect(skip).toHaveAttribute('href', '#main-content');
    expect(screen.getByRole('main')).toHaveAttribute('id', 'main-content');
  });

  it('switches to Urdu and applies RTL', async () => {
    mockCommands({
      session_status: () => ({
        schemaVersion: 1,
        authenticated: true,
        locked: false,
        user: owner,
        inactivityMinutes: 15,
      } satisfies SessionStatus),
      dashboard_summary: () => summary,
    });

    render(<App />);
    await screen.findByText('Clinic overview');

    const urBtn = screen.getAllByRole('button').find(b => b.getAttribute('aria-pressed') === 'false' && b.textContent && b.textContent !== 'English');
    fireEvent.click(urBtn!);

    await waitFor(() => expect(document.documentElement.dir).toBe('rtl'));
    expect(document.documentElement.lang).toBe('ur');
    expect(document.documentElement.lang).toBe('ur');
  });

  it('groups sidebar navigation and can collapse/expand it', async () => {
    localStorage.clear();
    mockCommands({
      session_status: () => ({
        schemaVersion: 1,
        authenticated: true,
        locked: false,
        user: owner,
        inactivityMinutes: 15,
      } satisfies SessionStatus),
      dashboard_summary: () => summary,
    });

    render(<App />);
    await screen.findByText('Clinic overview');

    expect(screen.getByText('Overview')).toBeInTheDocument();
    expect(screen.getByText('Administration')).toBeInTheDocument();

    const toggle = screen.getByRole('button', { name: 'Collapse sidebar' });
    fireEvent.click(toggle);

    expect(screen.getByRole('button', { name: 'Expand sidebar' })).toBeInTheDocument();
    expect(document.querySelector('.app-shell--collapsed')).not.toBeNull();
    expect(localStorage.getItem('en.sidebarCollapsed')).toBe('1');

    fireEvent.click(screen.getByRole('button', { name: 'Expand sidebar' }));
    expect(document.querySelector('.app-shell--collapsed')).toBeNull();
    expect(localStorage.getItem('en.sidebarCollapsed')).toBe('0');
  });

  it('shows only permitted dashboard quick actions', async () => {
    localStorage.clear();
    const receptionist: SessionUser = {
      ...owner,
      id: 'user-reception',
      username: 'front.desk',
      displayName: 'Front Desk',
      roleKey: 'receptionist',
      roleName: 'Receptionist',
      isOwner: false,
      permissions: ['dashboard.view', 'patients.view'],
    };

    mockCommands({
      session_status: () => ({
        schemaVersion: 1,
        authenticated: true,
        locked: false,
        user: receptionist,
        inactivityMinutes: 15,
      } satisfies SessionStatus),
      dashboard_summary: () => ({ ...summary, user: receptionist }),
    });

    render(<App />);
    expect(await screen.findByRole('heading', { name: 'Quick actions' })).toBeInTheDocument();
    expect(screen.getByRole('link', { name: /Patients/ })).toHaveAttribute('href', '#/patients');
    expect(screen.queryByRole('link', { name: /Billing/ })).not.toBeInTheDocument();
    expect(screen.queryByRole('link', { name: /Reports/ })).not.toBeInTheDocument();
  });
});





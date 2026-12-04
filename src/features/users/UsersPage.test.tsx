import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { RoleDto, UserDto } from '../../lib/contracts';
import { invokeCommand } from '../../lib/invoke';
import { UsersPage } from './UsersPage';

vi.mock('../../lib/invoke', () => ({ invokeCommand: vi.fn() }));

const mockedInvoke = vi.mocked(invokeCommand);

const owner: UserDto = {
  id: 'user-owner',
  username: 'owner',
  displayName: 'Dr Ayesha Khan',
  roleKey: 'owner',
  roleName: 'Owner',
  isOwner: true,
  isActive: true,
  mustChangePassword: false,
  lastLoginAt: null,
  createdAt: '2026-12-04T10:00:00.000Z',
};

const receptionist: UserDto = {
  id: 'user-reception',
  username: 'front.desk',
  displayName: 'Front Desk',
  roleKey: 'receptionist',
  roleName: 'Receptionist',
  isOwner: false,
  isActive: true,
  mustChangePassword: false,
  lastLoginAt: '2026-12-05T08:00:00.000Z',
  createdAt: '2026-12-04T10:00:00.000Z',
};

const role: RoleDto = {
  id: 'role-receptionist',
  key: 'receptionist',
  name: 'Receptionist',
  description: 'Registration, appointments, queue and payments',
  isSystem: true,
  permissions: [],
};

describe('UsersPage', () => {
  beforeEach(() => {
    mockedInvoke.mockReset();
  });

  it('lists real accounts and disables a user through the command boundary', async () => {
    mockedInvoke.mockImplementation(((command: string) => {
      if (command === 'list_users') return Promise.resolve([owner, receptionist]);
      if (command === 'list_roles') return Promise.resolve([role]);
      if (command === 'set_user_active') return Promise.resolve(null);
      return Promise.reject(new Error(`unexpected command: ${command}`));
    }) as never);

    render(<UsersPage locale="en" />);

    expect(await screen.findByText('Front Desk')).toBeInTheDocument();
    expect(screen.getByText('Dr Ayesha Khan')).toBeInTheDocument();
    expect(screen.getByText('front.desk')).toBeInTheDocument();

    fireEvent.click(screen.getAllByRole('button', { name: 'Disable' })[1]);

    await waitFor(() =>
      expect(mockedInvoke).toHaveBeenCalledWith('set_user_active', {
        userId: 'user-reception',
        active: false,
      }),
    );
  });

  it('shows a safe error and correlation id when a write is rejected', async () => {
    mockedInvoke.mockImplementation(((command: string) => {
      if (command === 'list_users') return Promise.resolve([owner]);
      if (command === 'list_roles') return Promise.resolve([role]);
      if (command === 'set_user_active') {
        return Promise.reject({
          schemaVersion: 1,
          code: 'USER_LAST_OWNER',
          message: 'The last active owner cannot be disabled.',
          retryable: false,
          correlationId: 'cor-last-owner',
        });
      }
      return Promise.reject(new Error(`unexpected command: ${command}`));
    }) as never);

    render(<UsersPage locale="en" />);
    await screen.findByText('Dr Ayesha Khan');

    fireEvent.click(screen.getAllByRole('button', { name: 'Disable' })[0]);

    expect(await screen.findByText('The last active owner cannot be disabled.')).toBeInTheDocument();
    expect(screen.getByText('cor-last-owner')).toBeInTheDocument();
  });
});

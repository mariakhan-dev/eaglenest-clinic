import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../lib/invoke';
import { SettingsPage } from './SettingsPage';

vi.mock('../../lib/invoke', () => ({ invokeCommand: vi.fn() }));

const mockedInvoke = vi.mocked(invokeCommand);

const profile = {
  name: 'EagleNest Clinic',
  phone: '+92 300 1234567',
  address: '12 Mall Road, Lahore',
  registrationText: 'PMDC-12345',
};

const updateStatus = {
  currentVersion: '0.1.0',
  channel: 'stable',
  autoCheck: true,
  intervalHours: 24,
  checkOnStartup: true,
  endpointBase: 'https://updates.eaglenest.example',
  lastCheckedAt: null,
  lastResult: null,
  lastError: null,
  available: null,
  downloaded: false,
  downloadedBytes: 0,
  activeOperations: [],
  history: [],
};

describe('SettingsPage', () => {
  beforeEach(() => {
    mockedInvoke.mockReset();
    mockedInvoke.mockImplementation(((command: string, args?: Record<string, unknown>) => {
      if (command === 'get_clinic_profile') return Promise.resolve(profile);
      if (command === 'get_security_settings') return Promise.resolve({ inactivityMinutes: 15 });
      if (command === 'get_update_status') return Promise.resolve(updateStatus);
      if (command === 'update_clinic_profile') return Promise.resolve(args?.request);
      if (command === 'update_security_settings') return Promise.resolve(args);
      if (command === 'change_password') return Promise.resolve(null);
      return Promise.reject(new Error(`unexpected command: ${command}`));
    }) as never);
  });

  it('loads the clinic profile and persists edits', { timeout: 15000 }, async () => {
    render(<SettingsPage locale="en" />);

    const nameInput = await screen.findByDisplayValue('EagleNest Clinic');
    fireEvent.change(nameInput, { target: { value: 'EagleNest Family Clinic' } });
    fireEvent.click(screen.getByRole('button', { name: 'Save clinic profile' }));

    expect(await screen.findByText('Clinic profile saved.')).toBeInTheDocument();
    expect(mockedInvoke).toHaveBeenCalledWith('update_clinic_profile', {
      request: {
        name: 'EagleNest Family Clinic',
        phone: profile.phone,
        address: profile.address,
        registrationText: profile.registrationText,
      },
    });
  });

  it('validates and saves the inactivity setting', { timeout: 15000 }, async () => {
    render(<SettingsPage locale="en" />);
    const input = await screen.findByDisplayValue('15');

    fireEvent.change(input, { target: { value: '20' } });
    fireEvent.click(screen.getByRole('button', { name: 'Save security setting' }));

    await waitFor(() =>
      expect(mockedInvoke).toHaveBeenCalledWith('update_security_settings', {
        inactivityMinutes: 20,
      }),
    );
    expect(await screen.findByText('Security setting saved.')).toBeInTheDocument();
  });

  it('changes the signed-in user password', { timeout: 15000 }, async () => {
    render(<SettingsPage locale="en" />);
    await screen.findByDisplayValue('EagleNest Clinic');

    fireEvent.change(screen.getByLabelText('Current password'), {
      target: { value: 'Clinic2026!' },
    });
    fireEvent.change(screen.getByLabelText('New password'), {
      target: { value: 'Clinic2027!' },
    });
    fireEvent.change(screen.getByLabelText('Confirm new password'), {
      target: { value: 'Clinic2027!' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Change password' }));

    await waitFor(() =>
      expect(mockedInvoke).toHaveBeenCalledWith('change_password', {
        currentPassword: 'Clinic2026!',
        newPassword: 'Clinic2027!',
      }),
    );
    expect(await screen.findByText('Password changed.')).toBeInTheDocument();
  });

  it('checks for updates and shows signed release notes', { timeout: 15000 }, async () => {
    mockedInvoke.mockImplementation(((command: string) => {
      if (command === 'get_clinic_profile') return Promise.resolve(profile);
      if (command === 'get_security_settings') return Promise.resolve({ inactivityMinutes: 15 });
      if (command === 'get_update_status') return Promise.resolve(updateStatus);
      if (command === 'check_for_updates')
        return Promise.resolve({
          ...updateStatus,
          lastResult: 'available',
          available: {
            version: '0.2.0',
            notes: 'Fixed billing totals.',
            publishedAt: '2026-12-01T00:00:00.000Z',
            currentVersion: '0.1.0',
          },
        });
      return Promise.reject(new Error(`unexpected command: ${command}`));
    }) as never);

    render(<SettingsPage locale="en" />);
    expect(await screen.findByText('Signed online updates')).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Check now' }));

    expect(await screen.findByText(/Available version: 0\.2\.0/)).toBeInTheDocument();
    expect(screen.getByText('Fixed billing totals.')).toBeInTheDocument();
  });

  it('keeps the app usable when an update check is offline', { timeout: 15000 }, async () => {
    mockedInvoke.mockImplementation(((command: string) => {
      if (command === 'get_clinic_profile') return Promise.resolve(profile);
      if (command === 'get_security_settings') return Promise.resolve({ inactivityMinutes: 15 });
      if (command === 'get_update_status') return Promise.resolve(updateStatus);
      if (command === 'check_for_updates')
        return Promise.resolve({
          ...updateStatus,
          lastResult: 'offline',
          lastError: 'connection refused',
          available: null,
        });
      return Promise.reject(new Error(`unexpected command: ${command}`));
    }) as never);

    render(<SettingsPage locale="en" />);
    expect(await screen.findByText('Signed online updates')).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Check now' }));

    expect(
      await screen.findByText(/The update server could not be reached/),
    ).toBeInTheDocument();
  });
});

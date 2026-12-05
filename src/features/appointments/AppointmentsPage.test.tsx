import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../lib/invoke';
import { AppointmentsPage } from './AppointmentsPage';

vi.mock('../../lib/invoke', () => ({ invokeCommand: vi.fn() }));
const mockedInvoke = vi.mocked(invokeCommand);

const appt = {
  id: 'a1', patientId: 'p1', patientNumber: 'P-1001', patientName: 'Ayesha Bibi',
  doctorId: 'd1', doctorName: 'Dr Ayesha Khan', serviceDate: '2026-12-05', startTime: '09:30',
  durationMinutes: 15, appointmentType: 'Consultation', reason: '', status: 'booked',
  tokenNumber: null, feeMinor: null, checkedInAt: null, createdAt: '2026-12-05T10:00:00Z',
};

describe('AppointmentsPage', () => {
  beforeEach(() => mockedInvoke.mockReset());

  it('reschedules a booked appointment through the command boundary', { timeout: 15000 }, async () => {
    mockedInvoke.mockImplementation(((command: string) => {
      if (command === 'list_appointments') return Promise.resolve([appt]);
      if (command === 'list_patients') return Promise.resolve([{ id: 'p1', fullName: 'Ayesha Bibi', patientNumber: 'P-1001' }]);
      if (command === 'list_appointment_staff') return Promise.resolve([{ id: 'd1', displayName: 'Dr Ayesha Khan', roleName: 'Owner' }]);
      if (command === 'reschedule_appointment') return Promise.resolve({ ...appt, startTime: '10:00' });
      return Promise.resolve(null);
    }) as never);

    render(<AppointmentsPage locale="en" />);
    fireEvent.click(await screen.findByRole('button', { name: 'Reschedule' }));
    const time = document.getElementById('resched-time') as HTMLInputElement;
    fireEvent.change(time, { target: { value: '10:00' } });
    const form = time.closest('form') as HTMLFormElement;
    fireEvent.submit(form);

    await waitFor(() => expect(mockedInvoke).toHaveBeenCalledWith('reschedule_appointment', expect.objectContaining({
      appointmentId: 'a1',
      request: expect.objectContaining({ startTime: '10:00' }),
    })));
  });
});

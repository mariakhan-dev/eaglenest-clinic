import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { PatientDto } from '../../lib/contracts';
import { invokeCommand } from '../../lib/invoke';
import { PatientsPage } from './PatientsPage';

vi.mock('../../lib/invoke', () => ({ invokeCommand: vi.fn() }));
const mockedInvoke = vi.mocked(invokeCommand);

const patient: PatientDto = {
  id: 'p1',
  patientNumber: 'P-1001',
  fullName: 'Ayesha Bibi',
  phone: '+92 300 1111111',
  gender: 'female',
  dateOfBirth: '1990-04-12',
  age: 36,
  guardianName: null,
  address: 'Lahore',
  notes: '',
  isArchived: false,
  lastVisitDate: null,
  nextAppointmentDate: null,
  alertCount: 0,
  createdAt: '2026-12-05T10:00:00Z',
};

describe('PatientsPage', () => {
  beforeEach(() => mockedInvoke.mockReset());

  it('registers a patient through the command boundary', async () => {
    mockedInvoke.mockImplementation(((command: string) => {
      if (command === 'list_patients') return Promise.resolve([]);
      if (command === 'create_patient') return Promise.resolve(patient);
      if (command === 'get_patient') return Promise.resolve({ patient, alerts: [] });
      return Promise.resolve(null);
    }) as never);

    render(<PatientsPage locale="en" />);
    fireEvent.click(await screen.findByRole('button', { name: 'Register patient' }));
    fireEvent.change(screen.getByLabelText('Full name'), { target: { value: 'Ayesha Bibi' } });
    fireEvent.change(screen.getByLabelText('Phone'), { target: { value: '+92 300 1111111' } });
    fireEvent.click(screen.getByRole('button', { name: 'Save' }));

    await waitFor(() =>
      expect(mockedInvoke).toHaveBeenCalledWith(
        'create_patient',
        expect.objectContaining({
          request: expect.objectContaining({ fullName: 'Ayesha Bibi', phone: '+92 300 1111111' }),
        }),
      ),
    );
  });
});

import { useEffect, useState, type FormEvent } from 'react';
import { FormField } from '../../components/FormField';
import type { AppointmentDto, CreateAppointmentRequest, PatientDto, StaffDto } from '../../lib/contracts';
import { AppCommandError } from '../../lib/errors';
import { invokeCommand } from '../../lib/invoke';
import { translate, type Locale } from '../../lib/i18n';
import { statusLabel, roleLabel } from '../../lib/labels';

interface Props {
  locale: Locale;
}

function todayIso(): string {
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

function addDays(iso: string, days: number): string {
  const d = new Date(iso + 'T00:00:00Z');
  d.setUTCDate(d.getUTCDate() + days);
  return d.toISOString().slice(0, 10);
}
function weekStart(iso: string): string {
  const d = new Date(iso + 'T00:00:00Z');
  const day = d.getUTCDay(); // 0 Sun
  const diff = (day === 0 ? -6 : 1 - day); // Monday start
  d.setUTCDate(d.getUTCDate() + diff);
  return d.toISOString().slice(0, 10);
}

export function AppointmentsPage({ locale }: Props) {
  const [date, setDate] = useState(todayIso());
  const [view, setView] = useState<'day' | 'week'>('day');
  const [appointments, setAppointments] = useState<AppointmentDto[]>([]);
  const [patients, setPatients] = useState<PatientDto[]>([]);
  const [staff, setStaff] = useState<StaffDto[]>([]);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [cancelId, setCancelId] = useState<string | null>(null);
  const [cancelReason, setCancelReason] = useState('');
  const [rescheduleId, setRescheduleId] = useState<string | null>(null);
  const [reschedule, setReschedule] = useState({ serviceDate: todayIso(), startTime: '09:00', durationMinutes: 15 });
  const [form, setForm] = useState<CreateAppointmentRequest>({
    patientId: '',
    doctorId: '',
    serviceDate: todayIso(),
    startTime: '09:00',
    durationMinutes: 15,
    appointmentType: 'Consultation',
    reason: '',
  });

  async function load(nextDate = date, nextView = view) {
    setLoading(true);
    setError(null);
    try {
      const from = nextView === 'week' ? weekStart(nextDate) : nextDate;
      const to = nextView === 'week' ? addDays(from, 6) : nextDate;
      const [rows, patientRows, staffRows] = await Promise.all([
        nextView === 'week'
          ? invokeCommand<AppointmentDto[]>('list_appointments_range', { from, to })
          : invokeCommand<AppointmentDto[]>('list_appointments', { date: nextDate }),
        invokeCommand<PatientDto[]>('list_patients', { search: null, includeArchived: false }),
        invokeCommand<StaffDto[]>('list_appointment_staff'),
      ]);
      setAppointments(rows);
      setPatients(patientRows);
      setStaff(staffRows);
      setForm((current) => ({
        ...current,
        serviceDate: nextDate,
        patientId: current.patientId || patientRows[0]?.id || '',
        doctorId: current.doctorId || staffRows[0]?.id || '',
      }));
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void load(date, view);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [date, view]);

  async function book(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await invokeCommand('create_appointment', { request: form });
      setNotice(translate(locale, 'appointments.booked'));
      await load();
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setBusy(false);
    }
  }

  async function checkIn(id: string) {
    setBusy(true);
    setError(null);
    try {
      await invokeCommand('check_in_appointment', { appointmentId: id });
      setNotice(translate(locale, 'appointments.updated'));
      await load();
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setBusy(false);
    }
  }

  async function cancel() {
    if (!cancelId) return;
    setBusy(true);
    setError(null);
    try {
      await invokeCommand('set_appointment_status', {
        appointmentId: cancelId,
        status: 'cancelled',
        reason: cancelReason,
      });
      setCancelId(null);
      setCancelReason('');
      setNotice(translate(locale, 'appointments.updated'));
      await load();
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setBusy(false);
    }
  }

  async function submitReschedule(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!rescheduleId) return;
    setBusy(true);
    setError(null);
    try {
      await invokeCommand('reschedule_appointment', { appointmentId: rescheduleId, request: reschedule });
      setRescheduleId(null);
      setNotice(translate(locale, 'appointments.rescheduled'));
      await load();
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setBusy(false);
    }
  }

  const field = (name: string) => error?.fieldErrors?.[name];

  return (
    <div className="page">
      <header className="page__header page__header--row">
        <div>
          <p className="eyebrow">{translate(locale, 'app.name')}</p>
          <h1>{translate(locale, 'appointments.title')}</h1>
          <p className="page__lede">{translate(locale, 'appointments.subtitle')}</p>
        </div>
        <div style={{ display: 'flex', gap: 12, alignItems: 'end', flexWrap: 'wrap' }}>
          <label className="field" style={{ minWidth: 220 }}>
            <span className="field__label">{translate(locale, 'appointments.date')}</span>
            <input type="date" value={date} onChange={(e) => setDate(e.target.value)} />
          </label>
          <div className="button-row segmented" role="group" aria-label={translate(locale, 'appointments.calendarView')}>
            <button type="button" className={`button button--small ${view === 'day' ? 'button--primary' : 'button--secondary'}`} onClick={() => setView('day')}>{translate(locale, 'appointments.dayView')}</button>
            <button type="button" className={`button button--small ${view === 'week' ? 'button--primary' : 'button--secondary'}`} onClick={() => setView('week')}>{translate(locale, 'appointments.weekView')}</button>
          </div>
        </div>
      </header>

      {error && (
        <div className="inline-alert" role="alert">
          <strong>{error.message}</strong>
          <span className="mono">{error.correlationId}</span>
        </div>
      )}
      {notice && !error && <p className="notice">{notice}</p>}

      <form className="card" onSubmit={book} noValidate>
        <div className="card__header">
          <h2>{translate(locale, 'appointments.book')}</h2>
        </div>
        <div className="form-grid">
          <FormField
            label={translate(locale, 'appointments.patient')}
            htmlFor="appt-patient"
            error={field('patientId')}
          >
            <select
              id="appt-patient"
              value={form.patientId}
              onChange={(e) => setForm({ ...form, patientId: e.target.value })}
              required
            >
              <option value="">{translate(locale, 'appointments.selectPatient')}</option>
              {patients.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.fullName} ({p.patientNumber})
                </option>
              ))}
            </select>
          </FormField>
          <FormField
            label={translate(locale, 'appointments.doctor')}
            htmlFor="appt-doctor"
            error={field('doctorId')}
          >
            <select
              id="appt-doctor"
              value={form.doctorId}
              onChange={(e) => setForm({ ...form, doctorId: e.target.value })}
              required
            >
              <option value="">{translate(locale, 'appointments.selectDoctor')}</option>
              {staff.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.displayName} ({roleLabel(locale, s.roleName)})
                </option>
              ))}
            </select>
          </FormField>
          <FormField label={translate(locale, 'appointments.date')} htmlFor="appt-date" error={field('serviceDate')}>
            <input
              id="appt-date"
              type="date"
              value={form.serviceDate}
              onChange={(e) => setForm({ ...form, serviceDate: e.target.value })}
              required
            />
          </FormField>
          <FormField label={translate(locale, 'appointments.time')} htmlFor="appt-time" error={field('startTime')}>
            <input
              id="appt-time"
              type="time"
              value={form.startTime}
              onChange={(e) => setForm({ ...form, startTime: e.target.value })}
              required
            />
          </FormField>
          <FormField
            label={translate(locale, 'appointments.duration')}
            htmlFor="appt-duration"
            error={field('durationMinutes')}
          >
            <input
              id="appt-duration"
              type="number"
              min={5}
              max={240}
              value={form.durationMinutes}
              onChange={(e) => setForm({ ...form, durationMinutes: Number(e.target.value) })}
            />
          </FormField>
          <FormField label={translate(locale, 'appointments.type')} htmlFor="appt-type">
            <input
              id="appt-type"
              value={form.appointmentType}
              onChange={(e) => setForm({ ...form, appointmentType: e.target.value })}
            />
          </FormField>
        </div>
        <FormField label={translate(locale, 'appointments.reason')} htmlFor="appt-reason">
          <input
            id="appt-reason"
            value={form.reason}
            onChange={(e) => setForm({ ...form, reason: e.target.value })}
          />
        </FormField>
        <div className="button-row">
          <button type="submit" className="button button--primary" disabled={busy}>
            {busy ? translate(locale, 'common.saving') : translate(locale, 'appointments.book')}
          </button>
        </div>
      </form>

      {cancelId && (
        <section className="card">
          <div className="card__header">
            <h2>{translate(locale, 'appointments.cancel')}</h2>
          </div>
          <FormField label={translate(locale, 'appointments.cancelReason')} htmlFor="cancel-reason" error={field('reason')}>
            <input id="cancel-reason" value={cancelReason} onChange={(e) => setCancelReason(e.target.value)} />
          </FormField>
          <div className="button-row">
            <button type="button" className="button button--primary" disabled={busy} onClick={() => void cancel()}>
              {translate(locale, 'appointments.cancel')}
            </button>
            <button type="button" className="button button--secondary" onClick={() => setCancelId(null)}>
              {translate(locale, 'common.cancel')}
            </button>
          </div>
        </section>
      )}

      {rescheduleId && (
        <form className="card" onSubmit={submitReschedule} noValidate>
          <div className="card__header">
            <h2>{translate(locale, 'appointments.rescheduleTitle')}</h2>
          </div>
          <div className="form-grid">
            <FormField label={translate(locale, 'appointments.date')} htmlFor="resched-date" error={field('serviceDate')}>
              <input id="resched-date" type="date" value={reschedule.serviceDate} onChange={(e) => setReschedule({ ...reschedule, serviceDate: e.target.value })} required />
            </FormField>
            <FormField label={translate(locale, 'appointments.time')} htmlFor="resched-time" error={field('startTime')}>
              <input id="resched-time" type="time" value={reschedule.startTime} onChange={(e) => setReschedule({ ...reschedule, startTime: e.target.value })} required />
            </FormField>
            <FormField label={translate(locale, 'appointments.duration')} htmlFor="resched-duration" error={field('durationMinutes')}>
              <input id="resched-duration" type="number" min={5} max={240} value={reschedule.durationMinutes} onChange={(e) => setReschedule({ ...reschedule, durationMinutes: Number(e.target.value) })} />
            </FormField>
          </div>
          <div className="button-row">
            <button type="submit" className="button button--primary" disabled={busy}>{busy ? translate(locale, 'common.saving') : translate(locale, 'appointments.reschedule')}</button>
            <button type="button" className="button button--secondary" onClick={() => setRescheduleId(null)}>{translate(locale, 'common.cancel')}</button>
          </div>
        </form>
      )}

      <section className="card" aria-labelledby="appointments-list-heading">
        <div className="card__header">
          <h2 id="appointments-list-heading">{translate(locale, 'appointments.title')}</h2>
          <span className="muted">{appointments.length}</span>
        </div>
        {loading ? (
          <p className="muted" role="status">{translate(locale, 'common.loading')}</p>
        ) : appointments.length === 0 ? (
          <p className="muted">{translate(locale, 'appointments.empty')}</p>
        ) : (
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  {view === 'week' && <th scope="col">{translate(locale, 'appointments.date')}</th>}
                  <th scope="col">{translate(locale, 'appointments.time')}</th>
                  <th scope="col">{translate(locale, 'appointments.patient')}</th>
                  <th scope="col">{translate(locale, 'appointments.doctor')}</th>
                  <th scope="col">{translate(locale, 'appointments.status')}</th>
                  <th scope="col">{translate(locale, 'appointments.token')}</th>
                  <th scope="col">{translate(locale, 'common.actions')}</th>
                </tr>
              </thead>
              <tbody>
                {appointments.map((appt) => (
                  <tr key={appt.id}>
                    {view === 'week' && <td className="mono">{appt.serviceDate}</td>}
                    <td className="mono">{appt.startTime}</td>
                    <td>
                      <strong>{appt.patientName}</strong>
                      <span className="muted block mono">{appt.patientNumber}</span>
                    </td>
                    <td>{appt.doctorName}</td>
                    <td><span className={`badge ${appt.status === 'completed' ? 'badge--ok' : appt.status === 'cancelled' || appt.status === 'no_show' ? 'badge--warn' : 'badge--neutral'}`}>{statusLabel(locale, appt.status)}</span></td>
                    <td className="mono">{appt.tokenNumber ?? translate(locale, 'common.none')}</td>
                    <td>
                      <div className="table-actions">
                        {appt.status === 'booked' && (
                          <button type="button" className="button button--small button--secondary" onClick={() => void checkIn(appt.id)} disabled={busy}>
                            {translate(locale, 'appointments.checkIn')}
                          </button>
                        )}
                        {appt.status === 'booked' && (
                          <button type="button" className="button button--small button--secondary" disabled={busy} onClick={() => { setRescheduleId(appt.id); setReschedule({ serviceDate: appt.serviceDate, startTime: appt.startTime, durationMinutes: appt.durationMinutes }); setCancelId(null); }}>
                            {translate(locale, 'appointments.reschedule')}
                          </button>
                        )}
                        {(appt.status === 'booked' || appt.status === 'waiting') && (
                          <button type="button" className="button button--small button--secondary" onClick={() => { setCancelId(appt.id); setCancelReason(''); setRescheduleId(null); }} disabled={busy}>
                            {translate(locale, 'appointments.cancel')}
                          </button>
                        )}
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  );
}

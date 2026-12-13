import { useEffect, useState, type FormEvent } from 'react';
import { FormField } from '../../components/FormField';
import type { PatientDto, QueueDto, StaffDto, WalkInRequest } from '../../lib/contracts';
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

export function QueuePage({ locale }: Props) {
  const [date, setDate] = useState(todayIso());
  const [queue, setQueue] = useState<QueueDto | null>(null);
  const [patients, setPatients] = useState<PatientDto[]>([]);
  const [staff, setStaff] = useState<StaffDto[]>([]);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [form, setForm] = useState<WalkInRequest>({
    patientId: '',
    doctorId: '',
    appointmentType: 'Walk-in',
    reason: '',
  });

  async function load(nextDate = date) {
    setLoading(true);
    setError(null);
    try {
      const [q, patientRows, staffRows] = await Promise.all([
        invokeCommand<QueueDto>('get_queue', { date: nextDate }),
        invokeCommand<PatientDto[]>('list_patients', { search: null, includeArchived: false }),
        invokeCommand<StaffDto[]>('list_appointment_staff'),
      ]);
      setQueue(q);
      setPatients(patientRows);
      setStaff(staffRows);
      setForm((c) => ({ ...c, patientId: c.patientId || patientRows[0]?.id || '', doctorId: c.doctorId || staffRows[0]?.id || '' }));
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => { void load(); /* eslint-disable-next-line react-hooks/exhaustive-deps */ }, [date]);

  async function addWalkIn(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await invokeCommand('create_walk_in', { request: form });
      setNotice(translate(locale, 'queue.walkInSaved'));
      await load();
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setBusy(false);
    }
  }

  async function setStatus(id: string, status: string) {
    setBusy(true);
    setError(null);
    try {
      await invokeCommand('set_appointment_status', { appointmentId: id, status, reason: null });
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
          <h1>{translate(locale, 'queue.title')}</h1>
          <p className="page__lede">{translate(locale, 'queue.subtitle')}</p>
        </div>
        <label className="field" style={{ minWidth: 220 }}>
          <span className="field__label">{translate(locale, 'queue.date')}</span>
          <input type="date" value={date} onChange={(e) => setDate(e.target.value)} />
        </label>
      </header>

      {error && <div className="inline-alert" role="alert"><strong>{error.message}</strong><span className="mono">{error.correlationId}</span></div>}
      {notice && !error && <p className="notice">{notice}</p>}

      <form className="card" onSubmit={addWalkIn} noValidate>
        <div className="card__header"><h2>{translate(locale, 'queue.walkIn')}</h2></div>
        <div className="form-grid">
          <FormField label={translate(locale, 'appointments.patient')} htmlFor="walkin-patient" error={field('patientId')}>
            <select id="walkin-patient" value={form.patientId} onChange={(e) => setForm({ ...form, patientId: e.target.value })} required>
              <option value="">{translate(locale, 'appointments.selectPatient')}</option>
              {patients.map((p) => <option key={p.id} value={p.id}>{p.fullName} ({p.patientNumber})</option>)}
            </select>
          </FormField>
          <FormField label={translate(locale, 'appointments.doctor')} htmlFor="walkin-doctor" error={field('doctorId')}>
            <select id="walkin-doctor" value={form.doctorId} onChange={(e) => setForm({ ...form, doctorId: e.target.value })} required>
              <option value="">{translate(locale, 'appointments.selectDoctor')}</option>
              {staff.map((s) => <option key={s.id} value={s.id}>{s.displayName} ({roleLabel(locale, s.roleName)})</option>)}
            </select>
          </FormField>
          <FormField label={translate(locale, 'appointments.type')} htmlFor="walkin-type">
            <input id="walkin-type" value={form.appointmentType} onChange={(e) => setForm({ ...form, appointmentType: e.target.value })} />
          </FormField>
          <FormField label={translate(locale, 'appointments.reason')} htmlFor="walkin-reason">
            <input id="walkin-reason" value={form.reason} onChange={(e) => setForm({ ...form, reason: e.target.value })} />
          </FormField>
        </div>
        <div className="button-row">
          <button type="submit" className="button button--primary" disabled={busy}>{busy ? translate(locale, 'common.saving') : translate(locale, 'queue.walkIn')}</button>
        </div>
      </form>

      {queue && (
        <section className="stat-grid" aria-label={translate(locale, 'queue.title')}>
          <article className="stat"><span className="stat__label">{translate(locale, 'queue.waiting')}</span><strong className="stat__value">{queue.waiting}</strong></article>
          <article className="stat"><span className="stat__label">{translate(locale, 'queue.called')}</span><strong className="stat__value">{queue.called}</strong></article>
          <article className="stat"><span className="stat__label">{translate(locale, 'queue.inConsultation')}</span><strong className="stat__value">{queue.inConsultation}</strong></article>
          <article className="stat"><span className="stat__label">{translate(locale, 'queue.completed')}</span><strong className="stat__value">{queue.completed}</strong></article>
        </section>
      )}

      <section className="card" aria-labelledby="queue-list-heading">
        <div className="card__header">
          <h2 id="queue-list-heading">{translate(locale, 'queue.title')}</h2>
          <span className="muted">{queue?.entries.length ?? 0}</span>
        </div>
        {loading ? <p className="muted" role="status">{translate(locale, 'common.loading')}</p>
          : !queue || queue.entries.length === 0 ? <p className="muted">{translate(locale, 'queue.empty')}</p>
          : (
            <div className="table-wrap">
              <table className="data-table">
                <thead><tr><th>{translate(locale, 'appointments.token')}</th><th>{translate(locale, 'appointments.patient')}</th><th>{translate(locale, 'appointments.doctor')}</th><th>{translate(locale, 'appointments.status')}</th><th>{translate(locale, 'common.actions')}</th></tr></thead>
                <tbody>
                  {queue.entries.map((entry) => (
                    <tr key={entry.id}>
                      <td className="mono"><strong>{entry.tokenNumber ?? '—'}</strong></td>
                      <td><strong>{entry.patientName}</strong><span className="muted block mono">{entry.patientNumber}</span></td>
                      <td>{entry.doctorName}</td>
                      <td><span className={`badge ${entry.status === 'completed' ? 'badge--ok' : entry.status === 'skipped' ? 'badge--warn' : 'badge--neutral'}`}>{statusLabel(locale, entry.status)}</span></td>
                      <td>
                        <div className="table-actions">
                          {entry.status === 'waiting' && <button type="button" className="button button--small button--secondary" disabled={busy} onClick={() => void setStatus(entry.id, 'called')}>{translate(locale, 'queue.call')}</button>}
                          {(entry.status === 'waiting' || entry.status === 'called') && <button type="button" className="button button--small button--secondary" disabled={busy} onClick={() => void setStatus(entry.id, 'in_consultation')}>{translate(locale, 'queue.start')}</button>}
                          {entry.status === 'in_consultation' && <button type="button" className="button button--small button--primary" disabled={busy} onClick={() => void setStatus(entry.id, 'completed')}>{translate(locale, 'queue.complete')}</button>}
                          {entry.status === 'called' && <button type="button" className="button button--small button--secondary" disabled={busy} onClick={() => void setStatus(entry.id, 'waiting')}>{translate(locale, 'queue.returnWaiting')}</button>}
                          {(entry.status === 'waiting' || entry.status === 'called') && <button type="button" className="button button--small button--secondary" disabled={busy} onClick={() => void setStatus(entry.id, 'skipped')}>{translate(locale, 'queue.skip')}</button>}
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

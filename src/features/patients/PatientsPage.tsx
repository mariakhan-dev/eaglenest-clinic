import { useEffect, useState, type FormEvent } from 'react';
import { FormField } from '../../components/FormField';
import type { CreatePatientRequest, PatientDetailDto, PatientDto } from '../../lib/contracts';
import { AppCommandError } from '../../lib/errors';
import { formatDate } from '../../lib/format';
import { invokeCommand } from '../../lib/invoke';
import { translate, type Locale } from '../../lib/i18n';
import { alertKindLabel, genderLabel } from '../../lib/labels';

interface Props {
  locale: Locale;
}

const EMPTY: CreatePatientRequest = {
  fullName: '',
  phone: '',
  gender: 'unknown',
  dateOfBirth: '',
  guardianName: '',
  address: '',
  notes: '',
};

export function PatientsPage({ locale }: Props) {
  const [patients, setPatients] = useState<PatientDto[]>([]);
  const [search, setSearch] = useState('');
  const [includeArchived, setIncludeArchived] = useState(false);
  const [selected, setSelected] = useState<PatientDetailDto | null>(null);
  const [showCreate, setShowCreate] = useState(false);
  const [form, setForm] = useState<CreatePatientRequest>(EMPTY);
  const [editing, setEditing] = useState(false);
  const [editForm, setEditForm] = useState<CreatePatientRequest>(EMPTY);
  const [busy, setBusy] = useState(false);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [alertKind, setAlertKind] = useState('allergy');
  const [alertText, setAlertText] = useState('');

  async function load(nextSearch = search, archived = includeArchived) {
    setLoading(true);
    setError(null);
    try {
      const rows = await invokeCommand<PatientDto[]>('list_patients', {
        search: nextSearch.trim() || null,
        includeArchived: archived,
      });
      setPatients(rows);
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setLoading(false);
    }
  }

  async function openPatient(id: string) {
    setError(null);
    try {
      const detail = await invokeCommand<PatientDetailDto>('get_patient', { patientId: id });
      setSelected(detail);
      setEditForm({
        fullName: detail.patient.fullName,
        phone: detail.patient.phone ?? '',
        gender: detail.patient.gender,
        dateOfBirth: detail.patient.dateOfBirth ?? '',
        guardianName: detail.patient.guardianName ?? '',
        address: detail.patient.address ?? '',
        notes: detail.patient.notes ?? '',
      });
    } catch (caught) {
      setError(AppCommandError.from(caught));
    }
  }

  useEffect(() => {
    void load();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [includeArchived]);

  async function submitCreate(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      const created = await invokeCommand<PatientDto>('create_patient', { request: form });
      setForm(EMPTY);
      setShowCreate(false);
      setNotice(translate(locale, 'patients.saved'));
      await load();
      await openPatient(created.id);
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setBusy(false);
    }
  }

  async function addAlert(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selected) return;
    setBusy(true);
    setError(null);
    try {
      await invokeCommand('add_patient_alert', {
        patientId: selected.patient.id,
        request: { kind: alertKind, text: alertText },
      });
      setAlertText('');
      setNotice(translate(locale, 'patients.alertSaved'));
      await load();
      await openPatient(selected.patient.id);
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setBusy(false);
    }
  }

  async function submitEdit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selected) return;
    setBusy(true);
    setError(null);
    try {
      const updated = await invokeCommand<PatientDto>('update_patient', {
        patientId: selected.patient.id,
        request: editForm,
      });
      setNotice(translate(locale, 'patients.updated'));
      setEditing(false);
      await load();
      await openPatient(updated.id);
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setBusy(false);
    }
  }

  async function toggleArchive() {
    if (!selected) return;
    setBusy(true);
    setError(null);
    try {
      const updated = await invokeCommand<PatientDto>('set_patient_archived', {
        patientId: selected.patient.id,
        archived: !selected.patient.isArchived,
      });
      await load();
      await openPatient(updated.id);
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
          <h1>{translate(locale, 'patients.title')}</h1>
          <p className="page__lede">{translate(locale, 'patients.subtitle')}</p>
        </div>
        <button
          type="button"
          className="button button--primary"
          onClick={() => setShowCreate((v) => !v)}
        >
          {translate(locale, 'patients.register')}
        </button>
      </header>

      {error && (
        <div className="inline-alert" role="alert">
          <strong>{error.message}</strong>
          <span className="mono">{error.correlationId}</span>
        </div>
      )}
      {notice && !error && <p className="notice">{notice}</p>}

      {showCreate && (
        <form className="card" onSubmit={submitCreate} noValidate>
          <div className="card__header">
            <h2>{translate(locale, 'patients.register')}</h2>
          </div>
          <div className="form-grid">
            <FormField
              label={translate(locale, 'patients.fullName')}
              htmlFor="patient-name"
              error={field('fullName')}
            >
              <input
                id="patient-name"
                value={form.fullName}
                onChange={(e) => setForm({ ...form, fullName: e.target.value })}
                required
              />
            </FormField>
            <FormField
              label={translate(locale, 'patients.phone')}
              htmlFor="patient-phone"
              error={field('phone')}
            >
              <input
                id="patient-phone"
                value={form.phone}
                onChange={(e) => setForm({ ...form, phone: e.target.value })}
                placeholder="+92"
              />
            </FormField>
            <FormField
              label={translate(locale, 'patients.gender')}
              htmlFor="patient-gender"
              error={field('gender')}
            >
              <select
                id="patient-gender"
                value={form.gender}
                onChange={(e) => setForm({ ...form, gender: e.target.value })}
              >
                <option value="unknown">{translate(locale, 'patients.unknown')}</option>
                <option value="female">{translate(locale, 'patients.female')}</option>
                <option value="male">{translate(locale, 'patients.male')}</option>
                <option value="other">{translate(locale, 'patients.other')}</option>
              </select>
            </FormField>
            <FormField
              label={translate(locale, 'patients.dob')}
              htmlFor="patient-dob"
              error={field('dateOfBirth')}
            >
              <input
                id="patient-dob"
                value={form.dateOfBirth}
                onChange={(e) => setForm({ ...form, dateOfBirth: e.target.value })}
                placeholder="1990-04-12"
              />
            </FormField>
            <FormField
              label={translate(locale, 'patients.guardian')}
              htmlFor="patient-guardian"
              error={field('guardianName')}
            >
              <input
                id="patient-guardian"
                value={form.guardianName}
                onChange={(e) => setForm({ ...form, guardianName: e.target.value })}
              />
            </FormField>
            <FormField
              label={translate(locale, 'patients.address')}
              htmlFor="patient-address"
              error={field('address')}
            >
              <input
                id="patient-address"
                value={form.address}
                onChange={(e) => setForm({ ...form, address: e.target.value })}
              />
            </FormField>
          </div>
          <FormField label={translate(locale, 'patients.notes')} htmlFor="patient-notes">
            <textarea
              id="patient-notes"
              value={form.notes}
              onChange={(e) => setForm({ ...form, notes: e.target.value })}
              rows={2}
            />
          </FormField>
          <div className="button-row">
            <button type="submit" className="button button--primary" disabled={busy}>
              {busy ? translate(locale, 'common.saving') : translate(locale, 'common.save')}
            </button>
          </div>
        </form>
      )}

      <div className="split-grid">
        <section className="card" aria-labelledby="patients-list-heading">
          <div className="card__header">
            <h2 id="patients-list-heading">{translate(locale, 'patients.title')}</h2>
            <span className="muted">{patients.length}</span>
          </div>

          <div className="toolbar">
            <input
              aria-label={translate(locale, 'common.search')}
              className="search-input"
              placeholder={translate(locale, 'patients.searchPlaceholder')}
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') void load();
              }}
            />
            <button type="button" className="button button--secondary" onClick={() => void load()}>
              {translate(locale, 'common.search')}
            </button>
            <label className="checkbox-row">
              <input
                type="checkbox"
                checked={includeArchived}
                onChange={(e) => setIncludeArchived(e.target.checked)}
              />
              <span>{translate(locale, 'patients.showArchived')}</span>
            </label>
          </div>

          {loading ? (
            <p className="muted" role="status">
              {translate(locale, 'common.loading')}
            </p>
          ) : patients.length === 0 ? (
            <p className="muted">{translate(locale, 'patients.empty')}</p>
          ) : (
            <div className="table-wrap">
              <table className="data-table">
                <thead>
                  <tr>
                    <th scope="col">{translate(locale, 'patients.number')}</th>
                    <th scope="col">{translate(locale, 'patients.fullName')}</th>
                    <th scope="col">{translate(locale, 'patients.phone')}</th>
                    <th scope="col">{translate(locale, 'patients.alerts')}</th>
                  </tr>
                </thead>
                <tbody>
                  {patients.map((patient) => (
                    <tr
                      key={patient.id}
                      className={selected?.patient.id === patient.id ? 'row--selected' : ''}
                      onClick={() => void openPatient(patient.id)}
                      onKeyDown={(e) => {
                        if (e.key === 'Enter') void openPatient(patient.id);
                      }}
                      tabIndex={0}
                    >
                      <td className="mono">{patient.patientNumber}</td>
                      <td>
                        <strong>{patient.fullName}</strong>
                        {patient.isArchived && (
                          <span className="badge badge--warn block">
                            {translate(locale, 'common.inactive')}
                          </span>
                        )}
                      </td>
                      <td className="mono">{patient.phone ?? translate(locale, 'common.none')}</td>
                      <td>{patient.alertCount}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </section>

        <section className="card" aria-labelledby="patient-detail-heading">
          <div className="card__header">
            <h2 id="patient-detail-heading">{translate(locale, 'patients.details')}</h2>
            {selected && (
              <div className="table-actions">
                <button type="button" className="button button--small button--secondary" disabled={busy} onClick={() => setEditing((v) => !v)}>
                  {translate(locale, 'patients.edit')}
                </button>
                <button type="button" className="button button--small button--secondary" disabled={busy} onClick={() => void toggleArchive()}>
                  {selected.patient.isArchived ? translate(locale, 'patients.restore') : translate(locale, 'patients.archive')}
                </button>
              </div>
            )}
          </div>

          {!selected ? (
            <p className="muted">{translate(locale, 'patients.select')}</p>
          ) : (
            <>
              {editing ? (
                <form className="form-grid" onSubmit={submitEdit} noValidate>
                  <FormField label={translate(locale, 'patients.fullName')} htmlFor="edit-name" error={field('fullName')}>
                    <input id="edit-name" value={editForm.fullName} onChange={(e) => setEditForm({ ...editForm, fullName: e.target.value })} required />
                  </FormField>
                  <FormField label={translate(locale, 'patients.phone')} htmlFor="edit-phone" error={field('phone')}>
                    <input id="edit-phone" value={editForm.phone} onChange={(e) => setEditForm({ ...editForm, phone: e.target.value })} placeholder="+92" />
                  </FormField>
                  <FormField label={translate(locale, 'patients.gender')} htmlFor="edit-gender" error={field('gender')}>
                    <select id="edit-gender" value={editForm.gender} onChange={(e) => setEditForm({ ...editForm, gender: e.target.value })}>
                      <option value="unknown">{translate(locale, 'patients.unknown')}</option>
                      <option value="female">{translate(locale, 'patients.female')}</option>
                      <option value="male">{translate(locale, 'patients.male')}</option>
                      <option value="other">{translate(locale, 'patients.other')}</option>
                    </select>
                  </FormField>
                  <FormField label={translate(locale, 'patients.dob')} htmlFor="edit-dob" error={field('dateOfBirth')}>
                    <input id="edit-dob" value={editForm.dateOfBirth} onChange={(e) => setEditForm({ ...editForm, dateOfBirth: e.target.value })} placeholder="1990-04-12" />
                  </FormField>
                  <FormField label={translate(locale, 'patients.guardian')} htmlFor="edit-guardian" error={field('guardianName')}>
                    <input id="edit-guardian" value={editForm.guardianName} onChange={(e) => setEditForm({ ...editForm, guardianName: e.target.value })} />
                  </FormField>
                  <FormField label={translate(locale, 'patients.address')} htmlFor="edit-address" error={field('address')}>
                    <input id="edit-address" value={editForm.address} onChange={(e) => setEditForm({ ...editForm, address: e.target.value })} />
                  </FormField>
                  <div style={{ gridColumn: '1 / -1' }}>
                    <FormField label={translate(locale, 'patients.notes')} htmlFor="edit-notes">
                      <textarea id="edit-notes" value={editForm.notes} onChange={(e) => setEditForm({ ...editForm, notes: e.target.value })} rows={2} />
                    </FormField>
                  </div>
                  <div className="button-row" style={{ gridColumn: '1 / -1' }}>
                    <button type="submit" className="button button--primary" disabled={busy}>{busy ? translate(locale, 'common.saving') : translate(locale, 'common.save')}</button>
                    <button type="button" className="button button--secondary" onClick={() => setEditing(false)}>{translate(locale, 'common.cancel')}</button>
                  </div>
                </form>
              ) : (
                <>
                <dl className="health-grid">
                  <div>
                    <dt>{translate(locale, 'patients.number')}</dt>
                    <dd className="mono">{selected.patient.patientNumber}</dd>
                  </div>
                  <div>
                    <dt>{translate(locale, 'patients.fullName')}</dt>
                    <dd>{selected.patient.fullName}</dd>
                  </div>
                  {selected.patient.phone && (
                    <div>
                      <dt>{translate(locale, 'patients.phone')}</dt>
                      <dd className="mono">{selected.patient.phone}</dd>
                    </div>
                  )}
                  {selected.patient.age != null && (
                    <div>
                      <dt>{translate(locale, 'patients.age')}</dt>
                      <dd>{selected.patient.age}</dd>
                    </div>
                  )}
                  {selected.patient.gender && selected.patient.gender !== 'unknown' && (
                    <div>
                      <dt>{translate(locale, 'patients.gender')}</dt>
                      <dd>{genderLabel(locale, selected.patient.gender)}</dd>
                    </div>
                  )}
                  {selected.patient.dateOfBirth && (
                    <div>
                      <dt>{translate(locale, 'patients.dob')}</dt>
                      <dd>{formatDate(selected.patient.dateOfBirth)}</dd>
                    </div>
                  )}
                  {selected.patient.address && (
                    <div>
                      <dt>{translate(locale, 'patients.address')}</dt>
                      <dd>{selected.patient.address}</dd>
                    </div>
                  )}
                  {selected.patient.guardianName && (
                    <div>
                      <dt>{translate(locale, 'patients.guardian')}</dt>
                      <dd>{selected.patient.guardianName}</dd>
                    </div>
                  )}
                </dl>
                {!selected.patient.phone && selected.patient.age == null && !selected.patient.dateOfBirth && !selected.patient.address && (
                  <p className="section-note">{translate(locale, 'patients.noDetails')}</p>
                )}
                </>
              )}

              <h3>{translate(locale, 'patients.alerts')}</h3>
              {selected.alerts.length === 0 ? (
                <p className="muted">{translate(locale, 'patients.noAlerts')}</p>
              ) : (
                <ul className="activity-list">
                  {selected.alerts.map((alert) => (
                    <li key={alert.id} className="activity">
                      <span className="badge badge--warn">{alertKindLabel(locale, alert.kind)}</span>
                      <div className="activity__body">
                        <strong>{alert.text}</strong>
                      </div>
                    </li>
                  ))}
                </ul>
              )}

              <form className="inline-form" onSubmit={addAlert}>
                <label className="field">
                  <span className="field__label">{translate(locale, 'patients.alertKind')}</span>
                  <select value={alertKind} onChange={(e) => setAlertKind(e.target.value)}>
                    <option value="allergy">{translate(locale, 'patients.allergy')}</option>
                    <option value="condition">{translate(locale, 'patients.condition')}</option>
                    <option value="warning">{translate(locale, 'patients.warning')}</option>
                  </select>
                </label>
                <label className="field" style={{ flex: 1 }}>
                  <span className="field__label">{translate(locale, 'patients.alertText')}</span>
                  <input
                    value={alertText}
                    onChange={(e) => setAlertText(e.target.value)}
                    required
                  />
                </label>
                <button type="submit" className="button button--secondary" disabled={busy}>
                  {translate(locale, 'patients.addAlert')}
                </button>
              </form>
            </>
          )}
        </section>
      </div>
    </div>
  );
}

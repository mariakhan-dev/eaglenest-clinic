import { useEffect, useState, type FormEvent } from 'react';
import { FormField } from '../../components/FormField';
import { ErrorNotice } from '../../components/ErrorNotice';
import type {
  BackupHistoryDto,
  BackupOperationResultDto,
  BackupSettingsDto,
  ClinicProfile,
  DiagnosticsInfoDto,
  HealthSnapshot,
  InvoicePrintSettingsDto,
  MedicineDto,
  MedicineInput,
  SecuritySettings,
  SupportBundleResultDto,
  UpdateClinicProfileRequest,
  UpdateSettingsDto,
  UpdateStatusDto,
  UpdateInstallResultDto,
  LicenseStatusDto,
} from '../../lib/contracts';
import { AppCommandError } from '../../lib/errors';
import { invokeCommand } from '../../lib/invoke';
import { translate, type Locale } from '../../lib/i18n';
import {
  backupKindLabel,
  statusLabel,
  updateChannelLabel,
  updateResultLabel,
} from '../../lib/labels';

interface Props {
  locale: Locale;
  focus?: 'backup';
}

type LoadState =
  | { kind: 'loading' }
  | { kind: 'ready'; profile: ClinicProfile; security: SecuritySettings }
  | { kind: 'error'; error: AppCommandError };

export function SettingsPage({ locale, focus }: Props) {
  const [state, setState] = useState<LoadState>({ kind: 'loading' });
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    if (focus === 'backup') {
      const el = document.getElementById('settings-backup');
      if (el) el.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }
  }, [focus, state.kind]);

  useEffect(() => {
    let active = true;
    setState({ kind: 'loading' });

    Promise.all([
      invokeCommand<ClinicProfile>('get_clinic_profile'),
      invokeCommand<SecuritySettings>('get_security_settings'),
    ])
      .then(([profile, security]) => {
        if (active) setState({ kind: 'ready', profile, security });
      })
      .catch((caught: unknown) => {
        if (active) setState({ kind: 'error', error: AppCommandError.from(caught) });
      });

    return () => {
      active = false;
    };
  }, [attempt]);

  return (
    <div className="page">
      <header className="page__header">
        <div>
          <p className="eyebrow">{translate(locale, 'app.name')}</p>
          <h1>{translate(locale, 'settings.title')}</h1>
          <p className="page__lede">{translate(locale, 'settings.subtitle')}</p>
        </div>
      </header>

      {state.kind === 'loading' && (
        <p className="muted" role="status">
          {translate(locale, 'common.loading')}
        </p>
      )}

      {state.kind === 'error' && (
        <ErrorNotice
          error={state.error}
          locale={locale}
          onRetry={() => setAttempt((value) => value + 1)}
        />
      )}

      {state.kind === 'ready' && (
        <>
          <ClinicProfileCard locale={locale} initial={state.profile} />
          <SecurityCard locale={locale} initial={state.security} />
          <PrescriptionSettingsCard locale={locale} />
          <LicenseCard locale={locale} />
          <UpdatesCard locale={locale} />
          <DiagnosticsCard locale={locale} />
          <PrintSettingsCard locale={locale} />
          <MedicineCatalogCard locale={locale} />
          <BackupCard locale={locale} />
          <PasswordCard locale={locale} />
        </>
      )}
    </div>
  );
}

function ClinicProfileCard({ locale, initial }: { locale: Locale; initial: ClinicProfile }) {
  const [values, setValues] = useState<UpdateClinicProfileRequest>({
    name: initial.name,
    phone: initial.phone,
    address: initial.address,
    registrationText: initial.registrationText,
  });
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [saved, setSaved] = useState(false);

  function update(field: keyof UpdateClinicProfileRequest, value: string) {
    setValues((current) => ({ ...current, [field]: value }));
    setSaved(false);
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setSubmitting(true);
    setError(null);
    setSaved(false);
    try {
      await invokeCommand<ClinicProfile>('update_clinic_profile', { request: values });
      setSaved(true);
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setSubmitting(false);
    }
  }

  const fieldError = (name: string) => error?.fieldErrors?.[name];

  return (
    <form className="card" onSubmit={submit} noValidate>
      <h2>{translate(locale, 'settings.clinicSection')}</h2>

      {error && (
        <div className="inline-alert" role="alert">
          <strong>{error.message}</strong>
          <span className="mono">{error.correlationId}</span>
        </div>
      )}
      {saved && (
        <p className="success-note" role="status">
          {translate(locale, 'settings.clinicSaved')}
        </p>
      )}

      <div className="form-grid">
        <FormField
          label={translate(locale, 'settings.name')}
          htmlFor="clinic-name"
          error={fieldError('name')}
        >
          <input
            id="clinic-name"
            value={values.name}
            onChange={(event) => update('name', event.target.value)}
            required
          />
        </FormField>
        <FormField
          label={translate(locale, 'settings.phone')}
          htmlFor="clinic-phone"
          error={fieldError('phone')}
        >
          <input
            id="clinic-phone"
            value={values.phone}
            onChange={(event) => update('phone', event.target.value)}
            inputMode="tel"
          />
        </FormField>
        <FormField
          label={translate(locale, 'settings.address')}
          htmlFor="clinic-address"
          error={fieldError('address')}
        >
          <input
            id="clinic-address"
            value={values.address}
            onChange={(event) => update('address', event.target.value)}
          />
        </FormField>
        <FormField
          label={translate(locale, 'settings.registration')}
          htmlFor="clinic-registration"
          error={fieldError('registrationText')}
        >
          <input
            id="clinic-registration"
            value={values.registrationText}
            onChange={(event) => update('registrationText', event.target.value)}
          />
        </FormField>
      </div>

      <div className="button-row">
        <button type="submit" className="button button--primary" disabled={submitting}>
          {submitting ? translate(locale, 'common.saving') : translate(locale, 'settings.saveClinic')}
        </button>
      </div>
    </form>
  );
}

function SecurityCard({ locale, initial }: { locale: Locale; initial: SecuritySettings }) {
  const [minutes, setMinutes] = useState(String(initial.inactivityMinutes));
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [saved, setSaved] = useState(false);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setSubmitting(true);
    setError(null);
    setSaved(false);
    try {
      await invokeCommand<SecuritySettings>('update_security_settings', {
        inactivityMinutes: Number(minutes),
      });
      setSaved(true);
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <form className="card" onSubmit={submit} noValidate>
      <h2>{translate(locale, 'settings.securitySection')}</h2>

      {error && (
        <div className="inline-alert" role="alert">
          <strong>{error.message}</strong>
          <span className="mono">{error.correlationId}</span>
        </div>
      )}
      {saved && (
        <p className="success-note" role="status">
          {translate(locale, 'settings.securitySaved')}
        </p>
      )}

      <FormField
        label={translate(locale, 'settings.inactivity')}
        htmlFor="inactivity-minutes"
        error={error?.fieldErrors?.['inactivityMinutes']}
        hint={translate(locale, 'settings.inactivityHint')}
      >
        <input
          id="inactivity-minutes"
          type="number"
          min={1}
          max={120}
          value={minutes}
          onChange={(event) => {
            setMinutes(event.target.value);
            setSaved(false);
          }}
          className="input--narrow"
          required
        />
      </FormField>

      <div className="button-row">
        <button type="submit" className="button button--primary" disabled={submitting}>
          {submitting
            ? translate(locale, 'common.saving')
            : translate(locale, 'settings.saveSecurity')}
        </button>
      </div>
    </form>
  );
}



function LicenseCard({ locale }: { locale: Locale }) {
  const [status, setStatus] = useState<LicenseStatusDto | null>(null);
  const [text, setText] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  async function load() { setError(null); try { setStatus(await invokeCommand<LicenseStatusDto>('get_license_status')); } catch (e) { setError(AppCommandError.from(e)); } }
  useEffect(() => { void load(); }, []);
  async function copyRequest() {
    if (!status?.requestCode) return;
    try { await navigator.clipboard.writeText(status.requestCode); setNotice(translate(locale,'license.copied')); }
    catch { setNotice(status.requestCode); }
  }
  async function importNow() {
    setBusy(true); setError(null); setNotice(null);
    try {
      const r = await invokeCommand<LicenseStatusDto>('import_license', { request: { licenseText: text } });
      setStatus(r); setText(''); setNotice(translate(locale,'license.imported'));
    } catch (e) { setError(AppCommandError.from(e)); } finally { setBusy(false); }
  }
  const tone = status?.state === 'active' || status?.state === 'trial' ? 'notice--success' : status?.state === 'grace' || status?.state === 'expired' ? 'notice--warn' : 'notice--danger';
  const stateLabel = !status
    ? translate(locale, 'common.none')
    : status.state === 'active'
      ? translate(locale, 'license.active')
      : status.state === 'trial'
        ? translate(locale, 'license.trial')
        : status.state === 'grace'
          ? translate(locale, 'license.grace')
          : status.state === 'expired'
            ? translate(locale, 'license.expired')
            : translate(locale, 'license.notActivated');
  return (
    <article className="card">
      <div className="card__header">
        <div>
          <p className="eyebrow">{translate(locale, 'license.eyebrow')}</p>
          <h2 className="card__title">{translate(locale, 'license.title')}</h2>
          <p className="section-note">{translate(locale, 'license.note')}</p>
        </div>
        <div className="actions">
          <button type="button" className="button button--secondary" onClick={() => void copyRequest()} disabled={!status?.requestCode}>{translate(locale,'license.copyRequest')}</button>
        </div>
      </div>
      {error && <ErrorNotice error={error} locale={locale} onRetry={() => void load()} />}
      {notice && <div className="notice notice--success">{notice}</div>}
      {status && (
        <div className={`notice ${tone}`}>
          <strong>{stateLabel}</strong>
          <div>{status.message}</div>
          {status.state === 'grace' && (
            <p className="notice__hint">{translate(locale, 'license.graceHint')}</p>
          )}
          {!status.canWrite && status.state !== 'grace' && (
            <p className="notice__hint">{translate(locale, 'license.blockedHint')}</p>
          )}
        </div>
      )}
      <div className="settings-grid">
        <div><p className="field-label">{translate(locale,'license.customer')}</p><p className="field-value">{status?.customerName || translate(locale, 'common.none')}</p></div>
        <div><p className="field-label">{translate(locale,'license.expiresAt')}</p><p className="field-value">{status?.expiresAt ? new Date(status.expiresAt).toLocaleString() : translate(locale, 'common.none')}</p></div>
        <div className="settings-grid__full"><p className="field-label">{translate(locale,'license.installationId')}</p><p className="field-value mono">{status?.installationId || translate(locale, 'common.none')}</p></div>
        <div className="settings-grid__full"><details className="details-block"><summary>{translate(locale,'license.requestCode')}</summary><pre className="code-block mono">{status?.requestCode || translate(locale,'common.none')}</pre><p className="field__hint">{translate(locale, 'license.requestHint')}</p></details></div>
      </div>
      <div className="divider" />
      <FormField label={translate(locale,'license.importLabel')} htmlFor="license-text" hint={translate(locale,'license.importHint')}>
        <textarea id="license-text" className="input" rows={5} value={text} onChange={(e) => setText(e.target.value)} placeholder={translate(locale,'license.importPlaceholder')} />
      </FormField>
      <div className="button-row" style={{marginTop:12}}>
        <button type="button" className="button button--primary" disabled={busy || !text.trim()} onClick={() => void importNow()}>{busy ? translate(locale,'common.saving') : translate(locale,'license.importAction')}</button>
      </div>
    </article>
  );
}

function UpdatesCard({ locale }: { locale: Locale }) {
  const [status, setStatus] = useState<UpdateStatusDto | null>(null);
  const [form, setForm] = useState<UpdateSettingsDto>({
    channel: 'stable',
    autoCheck: true,
    intervalHours: 24,
    checkOnStartup: true,
    endpointBase: 'https://updates.eaglenest.example',
  });
  const [busy, setBusy] = useState<'idle' | 'checking' | 'downloading' | 'installing'>('idle');
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  function adopt(next: UpdateStatusDto) {
    setStatus(next);
    setForm({
      channel: next.channel,
      autoCheck: next.autoCheck,
      intervalHours: next.intervalHours,
      checkOnStartup: next.checkOnStartup,
      endpointBase: next.endpointBase,
    });
  }

  async function load() {
    setError(null);
    adopt(await invokeCommand<UpdateStatusDto>('get_update_status'));
  }

  useEffect(() => {
    void load().catch((caught) => setError(AppCommandError.from(caught)));
  }, []);

  async function save() {
    setSaving(true);
    setError(null);
    setNotice(null);
    try {
      const saved = await invokeCommand<UpdateSettingsDto>('update_update_settings', { request: form });
      setForm(saved);
      setNotice(translate(locale, 'updates.saved'));
      await load();
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setSaving(false);
    }
  }

  async function checkNow() {
    setBusy('checking');
    setError(null);
    setNotice(null);
    try {
      const next = await invokeCommand<UpdateStatusDto>('check_for_updates');
      adopt(next);
      if (next.lastResult === 'offline') setNotice(translate(locale, 'updates.offlineNote'));
      else if (next.lastResult === 'no_update') setNotice(translate(locale, 'updates.noUpdate'));
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setBusy('idle');
    }
  }

  async function download() {
    setBusy('downloading');
    setError(null);
    setNotice(null);
    try {
      adopt(await invokeCommand<UpdateStatusDto>('download_update'));
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setBusy('idle');
    }
  }

  async function install() {
    if (!window.confirm(translate(locale, 'updates.installConfirm'))) return;
    setBusy('installing');
    setError(null);
    setNotice(null);
    try {
      const result = await invokeCommand<UpdateInstallResultDto>('install_update', {
        restartAfterInstall: true,
      });
      setNotice(result.message);
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setBusy('idle');
    }
  }

  const resultTone =
    status?.lastResult === 'failed'
      ? 'notice--danger'
      : status?.lastResult === 'offline'
        ? 'notice--warn'
        : status?.lastResult === 'no_update'
          ? 'notice--success'
          : '';
  const active = busy !== 'idle' || saving;

  return (
    <article className="card" id="settings-updates">
      <div className="card__header">
        <div>
          <p className="eyebrow">{translate(locale, 'updates.eyebrow')}</p>
          <h2 className="card__title">{translate(locale, 'updates.title')}</h2>
          <p className="section-note">{translate(locale, 'updates.note')}</p>
        </div>
        <div className="actions">
          <button
            type="button"
            className="button button--secondary"
            disabled={active}
            onClick={() => void checkNow()}
          >
            {busy === 'checking'
              ? translate(locale, 'updates.checking')
              : translate(locale, 'updates.checkNow')}
          </button>
          {status?.available && !status.downloaded && (
            <button
              type="button"
              className="button button--primary"
              disabled={active}
              onClick={() => void download()}
            >
              {busy === 'downloading'
                ? translate(locale, 'updates.downloading')
                : translate(locale, 'updates.download')}
            </button>
          )}
          {status?.downloaded && (
            <button
              type="button"
              className="button button--primary"
              disabled={active}
              onClick={() => void install()}
            >
              {busy === 'installing'
                ? translate(locale, 'updates.installing')
                : translate(locale, 'updates.install')}
            </button>
          )}
        </div>
      </div>

      {error && <ErrorNotice error={error} locale={locale} onRetry={() => void load().catch((caught) => setError(AppCommandError.from(caught)))} />}
      {notice && <div className="notice notice--success">{notice}</div>}
      {status && status.activeOperations.length > 0 && (
        <div className="notice notice--warn">{translate(locale, 'updates.busy')}</div>
      )}
      {status?.lastResult === 'failed' && (
        <div className={`notice ${resultTone}`}>
          <strong>{updateResultLabel(locale, status.lastResult)}</strong>
          {status.lastError && <p className="notice__hint mono" style={{ wordBreak: 'break-word' }}>{status.lastError}</p>}
        </div>
      )}

      <div className="settings-grid">
        <div>
          <p className="field-label">{translate(locale, 'updates.currentVersion')}</p>
          <p className="field-value">{status?.currentVersion ?? 'â€”'}</p>
        </div>
        <div>
          <p className="field-label">{translate(locale, 'updates.channel')}</p>
          <p className="field-value">{updateChannelLabel(locale, status?.channel)}</p>
        </div>
        <div>
          <p className="field-label">{translate(locale, 'updates.lastChecked')}</p>
          <p className="field-value">{status?.lastCheckedAt ? new Date(status.lastCheckedAt).toLocaleString() : translate(locale, 'common.none')}</p>
        </div>
        <div>
          <p className="field-label">{translate(locale, 'updates.lastResult')}</p>
          <p className="field-value">{updateResultLabel(locale, status?.lastResult)}</p>
        </div>
      </div>

      {status?.available && (
        <div className="notice">
          <strong>{translate(locale, 'updates.availableVersion')}: {status.available.version}</strong>
          {status.available.publishedAt && (
            <p className="notice__hint">{new Date(status.available.publishedAt).toLocaleString()}</p>
          )}
          {status.available.notes && (
            <>
              <p className="field-label" style={{ marginTop: 10 }}>{translate(locale, 'updates.releaseNotes')}</p>
              <p style={{ whiteSpace: 'pre-wrap' }}>{status.available.notes}</p>
            </>
          )}
        </div>
      )}

      <div className="divider" />
      <div className="form-grid">
        <label className="field">
          <span className="field__label">{translate(locale, 'updates.channel')}</span>
          <select value={form.channel} onChange={(event) => setForm({ ...form, channel: event.target.value })}>
            <option value="stable">{translate(locale, 'updates.channelStable')}</option>
            <option value="beta">{translate(locale, 'updates.channelBeta')}</option>
          </select>
        </label>
        <label className="field">
          <span className="field__label">{translate(locale, 'updates.interval')}</span>
          <input
            className="input input--narrow"
            type="number"
            min={0}
            max={720}
            value={form.intervalHours}
            onChange={(event) => setForm({ ...form, intervalHours: Number(event.target.value || 0) })}
          />
        </label>
        <label className="field field--full">
          <span className="field__label">{translate(locale, 'updates.endpoint')}</span>
          <input
            className="input"
            value={form.endpointBase}
            onChange={(event) => setForm({ ...form, endpointBase: event.target.value })}
            placeholder="https://updates.eaglenest.example"
          />
          <span className="field__hint">{translate(locale, 'updates.endpointHint')}</span>
        </label>
        <label className="checkbox-row">
          <input
            type="checkbox"
            checked={form.autoCheck}
            onChange={(event) => setForm({ ...form, autoCheck: event.target.checked })}
          />
          <span>{translate(locale, 'updates.autoCheck')}</span>
        </label>
        <label className="checkbox-row">
          <input
            type="checkbox"
            checked={form.checkOnStartup}
            onChange={(event) => setForm({ ...form, checkOnStartup: event.target.checked })}
          />
          <span>{translate(locale, 'updates.checkOnStartup')}</span>
        </label>
      </div>
      <div className="button-row" style={{ marginTop: 12 }}>
        <button type="button" className="button button--secondary" disabled={active} onClick={() => void save()}>
          {translate(locale, 'updates.save')}
        </button>
      </div>

      <div className="divider" />
      <h3 className="card__title">{translate(locale, 'updates.history')}</h3>
      {!status || status.history.length === 0 ? (
        <p className="muted">{translate(locale, 'updates.noHistory')}</p>
      ) : (
        <div className="table-wrap">
          <table className="data-table">
            <thead>
              <tr>
                <th>{translate(locale, 'updates.when')}</th>
                <th>{translate(locale, 'updates.result')}</th>
                <th>{translate(locale, 'updates.version')}</th>
                <th>{translate(locale, 'updates.notes')}</th>
              </tr>
            </thead>
            <tbody>
              {status.history.map((entry) => (
                <tr key={entry.id}>
                  <td>{new Date(entry.checkedAt).toLocaleString()}</td>
                  <td>
                    <span className={`badge ${entry.result === 'failed' ? 'badge--danger' : entry.result === 'offline' ? 'badge--warn' : 'badge--ok'}`}>
                      {updateResultLabel(locale, entry.result)}
                    </span>
                  </td>
                  <td className="mono">
                    {entry.toVersion ? `${entry.fromVersion} â†’ ${entry.toVersion}` : entry.fromVersion}
                  </td>
                  <td style={{ wordBreak: 'break-word' }}>
                    {entry.releaseNotes || entry.errorMessage || translate(locale, 'common.none')}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </article>
  );
}

function DiagnosticsCard({ locale }: { locale: Locale }) {
  const [health, setHealth] = useState<HealthSnapshot | null>(null);
  const [diag, setDiag] = useState<DiagnosticsInfoDto | null>(null);
  const [error, setError] = useState<AppCommandError | null>(null);
  async function load() {
    setError(null);
    try {
      const [h, d] = await Promise.all([
        invokeCommand<HealthSnapshot>('app_health'),
        invokeCommand<DiagnosticsInfoDto>('diagnostics_info'),
      ]);
      setHealth(h); setDiag(d);
    } catch (e) { setError(AppCommandError.from(e)); }
  }
  useEffect(() => { void load(); }, []);
  return (
    <article className="card">
      <div className="card__header">
        <div>
          <p className="eyebrow">{translate(locale, 'diagnostics.eyebrow')}</p>
          <h2 className="card__title">{translate(locale, 'diagnostics.title')}</h2>
          <p className="section-note">{translate(locale, 'diagnostics.note')}</p>
        </div>
        <div className="actions">
          <button type="button" className="button button--secondary" onClick={() => void load()}>{translate(locale, 'reports.refresh')}</button>
        </div>
      </div>
      {error && <ErrorNotice error={error} locale={locale} onRetry={() => void load()} />}
      {diag?.restorePending && <div className="notice notice--warn">{translate(locale, 'diagnostics.restorePending')}</div>}
      <div className="settings-grid">
        <div><p className="field-label">{translate(locale, 'diagnostics.appVersion')}</p><p className="field-value">{health?.appVersion ?? translate(locale, 'common.none')}</p></div>
        <div><p className="field-label">{translate(locale, 'diagnostics.dbStatus')}</p><p className="field-value">{health ? (health.database.ready ? translate(locale,'diagnostics.ready') : translate(locale,'diagnostics.notReady')) : translate(locale, 'common.none')}</p></div>
        <div><p className="field-label">{translate(locale, 'diagnostics.schema')}</p><p className="field-value">{health?.database.schema ?? translate(locale, 'common.none')}</p></div>
        <div><p className="field-label">{translate(locale, 'diagnostics.integrity')}</p><p className="field-value">{health?.database.integrity ?? translate(locale, 'common.none')}</p></div>
        <div><p className="field-label">{translate(locale, 'diagnostics.journal')}</p><p className="field-value">{health?.database.journalMode ?? translate(locale, 'common.none')}</p></div>
        <div><p className="field-label">{translate(locale, 'diagnostics.foreignKeys')}</p><p className="field-value">{health ? (health.database.foreignKeys ? 'ON' : 'OFF') : translate(locale, 'common.none')}</p></div>
        <div className="settings-grid__full"><p className="field-label">{translate(locale, 'diagnostics.dbPath')}</p><p className="field-value mono">{diag?.dbPath || translate(locale, 'common.none')}</p></div>
        <div className="settings-grid__full"><p className="field-label">{translate(locale, 'diagnostics.logDir')}</p><p className="field-value mono">{diag?.logDir || translate(locale, 'common.none')}</p></div>
      </div>
    </article>
  );
}

function BackupCard({ locale }: { locale: Locale }) {
  const [settings, setSettings] = useState<BackupSettingsDto>({ destinationDir: '', autoOnClose: true, retentionCount: 10, intervalMinutes: 0 });
  const [history, setHistory] = useState<BackupHistoryDto[]>([]);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [verifyPath, setVerifyPath] = useState('');
  const [restorePath, setRestorePath] = useState('');

  async function load() {
    const [s, h] = await Promise.all([
      invokeCommand<BackupSettingsDto>('get_backup_settings'),
      invokeCommand<BackupHistoryDto[]>('list_backups'),
    ]);
    setSettings(s); setHistory(h);
  }
  useEffect(() => { void load().catch((e) => setError(AppCommandError.from(e))); }, []);

  async function save() {
    setBusy(true); setError(null); setNotice(null);
    try { const s = await invokeCommand<BackupSettingsDto>('update_backup_settings', { request: settings }); setSettings(s); setNotice(translate(locale, 'backup.saved')); }
    catch (e) { setError(AppCommandError.from(e)); }
    finally { setBusy(false); }
  }
  async function createNow() {
    setBusy(true); setError(null); setNotice(null);
    try { const r = await invokeCommand<BackupOperationResultDto>('create_backup', { request: { kind: 'manual' } }); setNotice(r.message); await load(); }
    catch (e) { setError(AppCommandError.from(e)); }
    finally { setBusy(false); }
  }
  async function verify() {
    setBusy(true); setError(null); setNotice(null);
    try { const r = await invokeCommand<BackupOperationResultDto>('verify_backup', { request: { packagePath: verifyPath } }); setNotice(r.message); await load(); }
    catch (e) { setError(AppCommandError.from(e)); }
    finally { setBusy(false); }
  }
  async function restore() {
    if (!window.confirm(translate(locale, 'backup.restoreConfirm'))) return;
    setBusy(true); setError(null); setNotice(null);
    try { const r = await invokeCommand<BackupOperationResultDto>('restore_backup', { request: { packagePath: restorePath } }); setNotice(r.message); }
    catch (e) { setError(AppCommandError.from(e)); }
    finally { setBusy(false); }
  }
  async function supportBundle() {
    setBusy(true); setError(null); setNotice(null);
    try { const r = await invokeCommand<SupportBundleResultDto>('create_support_bundle'); setNotice(`${r.message} (${r.path})`); }
    catch (e) { setError(AppCommandError.from(e)); }
    finally { setBusy(false); }
  }

  return (
    <article className="card" id="settings-backup">
      <div className="card__header">
        <div>
          <p className="eyebrow">{translate(locale, 'backup.eyebrow')}</p>
          <h2 className="card__title">{translate(locale, 'backup.title')}</h2>
          <p className="section-note">{translate(locale, 'backup.note')}</p>
          <p className="section-note">{translate(locale, 'backup.scheduleNote')}</p>
        </div>
        <div className="actions">
          <button type="button" className="button button--primary" disabled={busy} onClick={() => void createNow()}>{busy ? translate(locale, 'common.saving') : translate(locale, 'backup.createNow')}</button>
          <button type="button" className="button button--secondary" disabled={busy} onClick={() => void supportBundle()}>{translate(locale, 'backup.supportBundle')}</button>
        </div>
      </div>
      {error && <ErrorNotice error={error} locale={locale} onRetry={() => void load().catch((e) => setError(AppCommandError.from(e)))} />}
      {notice && <div className="notice notice--success">{notice}</div>}
      <div className="form-grid">
        <FormField label={translate(locale, 'backup.destination')} htmlFor="backup-dest">
          <input id="backup-dest" className="input" value={settings.destinationDir} onChange={(e) => setSettings({ ...settings, destinationDir: e.target.value })} placeholder="C:\\EagleNestBackups" />
        </FormField>
        <FormField label={translate(locale, 'backup.retention')} htmlFor="backup-retention">
          <input id="backup-retention" className="input input--narrow" type="number" min={1} max={100} value={settings.retentionCount} onChange={(e) => setSettings({ ...settings, retentionCount: Number(e.target.value || 10) })} />
        </FormField>
        <FormField label={translate(locale, 'backup.intervalMinutes')} htmlFor="backup-interval">
          <input id="backup-interval" className="input input--narrow" type="number" min={0} max={1440} value={settings.intervalMinutes} onChange={(e) => setSettings({ ...settings, intervalMinutes: Number(e.target.value || 0) })} />
        </FormField>
        <label className="checkbox-row">
          <input type="checkbox" checked={settings.autoOnClose} onChange={(e) => setSettings({ ...settings, autoOnClose: e.target.checked })} />
          <span>{translate(locale, 'backup.autoOnClose')}</span>
        </label>
      </div>
      <div className="button-row" style={{ marginTop: 12 }}>
        <button type="button" className="button button--secondary" disabled={busy} onClick={() => void save()}>{translate(locale, 'backup.save')}</button>
      </div>

      <div className="divider" />
      <h3 className="card__title">{translate(locale, 'backup.verifyRestoreTitle')}</h3>
      <p className="section-note">{translate(locale, 'backup.verifyRestoreNote')}</p>
      <div className="form-grid">
        <div className="full-width">
          <FormField label={translate(locale, 'backup.packagePath')} htmlFor="backup-verify">
            <input id="backup-verify" className="input" value={verifyPath} onChange={(e) => { setVerifyPath(e.target.value); setRestorePath(e.target.value); }} placeholder={translate(locale, 'backup.packagePlaceholder')} />
          </FormField>
        </div>
      </div>
      <div className="button-row">
        <button type="button" className="button button--secondary" disabled={busy || !verifyPath.trim()} onClick={() => void verify()}>{translate(locale, 'backup.verify')}</button>
        <button type="button" className="button button--danger" disabled={busy || !restorePath.trim()} onClick={() => void restore()}>{translate(locale, 'backup.restore')}</button>
        <button type="button" className="button button--secondary" onClick={() => void invokeCommand('exit_app').catch(() => window.close())}>{translate(locale, 'backup.restartNow')}</button>
      </div>

      <div className="divider" />
      <h3 className="card__title">{translate(locale, 'backup.history')}</h3>
      {history.length === 0 ? <p className="muted">{translate(locale, 'backup.noHistory')}</p> : (
        <div className="table-wrap"><table className="data-table">
          <thead><tr><th>{translate(locale, 'backup.when')}</th><th>{translate(locale, 'backup.kind')}</th><th>{translate(locale, 'backup.status')}</th><th>{translate(locale, 'backup.package')}</th></tr></thead>
          <tbody>{history.map((b) => <tr key={b.id}><td>{new Date(b.createdAt).toLocaleString()}</td><td>{backupKindLabel(locale, b.kind)}</td><td><span className={`badge ${b.status === 'failed' ? 'badge--danger' : 'badge--ok'}`}>{statusLabel(locale, b.status)}</span></td><td className="mono" style={{wordBreak:'break-all'}}>{b.packageName}</td></tr>)}</tbody>
        </table></div>
      )}
    </article>
  );
}
function PasswordCard({ locale }: { locale: Locale }) {
  const [current, setCurrent] = useState('');
  const [next, setNext] = useState('');
  const [confirm, setConfirm] = useState('');
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [saved, setSaved] = useState(false);
  const [mismatch, setMismatch] = useState(false);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (next !== confirm) {
      setMismatch(true);
      return;
    }
    setMismatch(false);
    setSubmitting(true);
    setError(null);
    setSaved(false);
    try {
      await invokeCommand('change_password', {
        currentPassword: current,
        newPassword: next,
      });
      setCurrent('');
      setNext('');
      setConfirm('');
      setSaved(true);
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <form className="card" onSubmit={submit} noValidate>
      <h2>{translate(locale, 'settings.passwordSection')}</h2>

      {error && (
        <div className="inline-alert" role="alert">
          <strong>{error.message}</strong>
          <span className="mono">{error.correlationId}</span>
        </div>
      )}
      {saved && (
        <p className="success-note" role="status">
          {translate(locale, 'settings.passwordChanged')}
        </p>
      )}

      <div className="form-grid">
        <FormField
          label={translate(locale, 'settings.currentPassword')}
          htmlFor="current-password"
          error={error?.fieldErrors?.['currentPassword']}
        >
          <input
            id="current-password"
            type="password"
            value={current}
            onChange={(event) => {
              setCurrent(event.target.value);
              setSaved(false);
            }}
            autoComplete="current-password"
            required
          />
        </FormField>
        <FormField
          label={translate(locale, 'settings.newPassword')}
          htmlFor="settings-new-password"
          error={error?.fieldErrors?.['newPassword']}
          hint={translate(locale, 'auth.setup.passwordHint')}
        >
          <input
            id="settings-new-password"
            type="password"
            value={next}
            onChange={(event) => {
              setNext(event.target.value);
              setSaved(false);
            }}
            autoComplete="new-password"
            required
          />
        </FormField>
        <FormField
          label={translate(locale, 'settings.confirmPassword')}
          htmlFor="settings-confirm-password"
          error={mismatch ? translate(locale, 'settings.confirmPassword') : undefined}
        >
          <input
            id="settings-confirm-password"
            type="password"
            value={confirm}
            onChange={(event) => {
              setConfirm(event.target.value);
              setSaved(false);
            }}
            autoComplete="new-password"
            required
          />
        </FormField>
      </div>

      <div className="button-row">
        <button type="submit" className="button button--primary" disabled={submitting}>
          {submitting
            ? translate(locale, 'common.saving')
            : translate(locale, 'settings.changePassword')}
        </button>
      </div>
    </form>
  );
}


function PrescriptionSettingsCard({ locale }: { locale: Locale }) {
  const [paperSize, setPaperSize] = useState('A5');
  const [footer, setFooter] = useState('');
  const [busy, setBusy] = useState(false); const [saved, setSaved] = useState(false); const [error, setError] = useState<AppCommandError | null>(null);
  useEffect(() => { (async()=>{ try { const r = await invokeCommand<{paperSize:string; footer:string}>('get_prescription_settings'); setPaperSize(r.paperSize); setFooter(r.footer); } catch(e){ setError(AppCommandError.from(e)); } })(); }, []);
  async function submit(e: FormEvent) { e.preventDefault(); setBusy(true); setSaved(false); setError(null); try { await invokeCommand('update_prescription_settings', { request: { paperSize, footer } }); setSaved(true); } catch(err){ setError(AppCommandError.from(err)); } finally { setBusy(false); } }
  return <form className="card" onSubmit={submit}><h2>{translate(locale,'prescriptionSettings.title')}</h2>
    {error && <div className="inline-alert" role="alert"><strong>{error.message}</strong></div>}
    {saved && <p className="success-note" role="status">{translate(locale,'prescriptionSettings.saved')}</p>}
    <div className="form-grid">
      <label className="field"><span className="field__label">{translate(locale,'prescriptionSettings.paperSize')}</span><select value={paperSize} onChange={(e)=>setPaperSize(e.target.value)}><option value="A5">A5</option><option value="A4">A4</option></select></label>
      <label className="field field--full"><span className="field__label">{translate(locale,'prescriptionSettings.footer')}</span><input value={footer} onChange={(e)=>setFooter(e.target.value)} /></label>
    </div>
    <div className="button-row"><button type="submit" className="button button--primary" disabled={busy}>{busy?translate(locale,'common.saving'):translate(locale,'common.save')}</button></div>
  </form>;
}

function PrintSettingsCard({ locale }: { locale: Locale }) {
  const [form, setForm] = useState({
    invoicePaper: 'A4', invoiceMarginMm: '12', invoiceFooter: '',
    receiptPaper: 'A5', receiptMarginMm: '10', receiptFooter: '',
  });
  const [busy, setBusy] = useState(false); const [saved, setSaved] = useState(false); const [error, setError] = useState<AppCommandError | null>(null);
  useEffect(() => { (async () => {
    try {
      const r = await invokeCommand<InvoicePrintSettingsDto>('get_print_settings');
      setForm({ invoicePaper: r.invoice.paper, invoiceMarginMm: r.invoice.marginMm, invoiceFooter: r.invoice.footer, receiptPaper: r.receipt.paper, receiptMarginMm: r.receipt.marginMm, receiptFooter: r.receipt.footer });
    } catch (e) { setError(AppCommandError.from(e)); }
  })(); }, []);
  async function submit(e: FormEvent) {
    e.preventDefault(); setBusy(true); setSaved(false); setError(null);
    try { await invokeCommand('update_print_settings', { request: form }); setSaved(true); }
    catch (err) { setError(AppCommandError.from(err)); } finally { setBusy(false); }
  }
  function set<K extends keyof typeof form>(k: K, v: string) { setForm(c => ({ ...c, [k]: v })); setSaved(false); }
  return <form className="card" onSubmit={submit}>
    <h2>{translate(locale, 'printSettings.title')}</h2>
    <p className="muted">{translate(locale, 'printSettings.subtitle')}</p>
    {error && <div className="inline-alert" role="alert"><strong>{error.message}</strong></div>}
    {saved && <p className="success-note" role="status">{translate(locale, 'printSettings.saved')}</p>}
    <div className="form-grid">
      <label className="field"><span className="field__label">{translate(locale, 'printSettings.invoicePaper')}</span><select value={form.invoicePaper} onChange={e=>set('invoicePaper', e.target.value)}><option value="A4">A4</option><option value="A5">A5</option><option value="Letter">{translate(locale, 'printSettings.paper.letter')}</option></select></label>
      <label className="field"><span className="field__label">{translate(locale, 'printSettings.marginMm')}</span><input value={form.invoiceMarginMm} onChange={e=>set('invoiceMarginMm', e.target.value)} /></label>
      <label className="field field--full"><span className="field__label">{translate(locale, 'printSettings.invoiceFooter')}</span><input value={form.invoiceFooter} onChange={e=>set('invoiceFooter', e.target.value)} /></label>
      <label className="field"><span className="field__label">{translate(locale, 'printSettings.receiptPaper')}</span><select value={form.receiptPaper} onChange={e=>set('receiptPaper', e.target.value)}><option value="A5">A5</option><option value="A4">A4</option><option value="Thermal80">{translate(locale, 'printSettings.paper.thermal80')}</option></select></label>
      <label className="field"><span className="field__label">{translate(locale, 'printSettings.marginMm')}</span><input value={form.receiptMarginMm} onChange={e=>set('receiptMarginMm', e.target.value)} /></label>
      <label className="field field--full"><span className="field__label">{translate(locale, 'printSettings.receiptFooter')}</span><input value={form.receiptFooter} onChange={e=>set('receiptFooter', e.target.value)} /></label>
    </div>
    <div className="button-row"><button type="submit" className="button button--primary" disabled={busy}>{busy ? translate(locale,'common.saving') : translate(locale,'common.save')}</button></div>
  </form>;
}

function MedicineCatalogCard({ locale }: { locale: Locale }) {
  const empty: MedicineInput = { id: null, displayName:'', genericName:'', strength:'', form:'', route:'', defaultInstructions:'', isFavorite:false, isActive:true, notes:'' };
  const [items, setItems] = useState<MedicineDto[]>([]);
  const [form, setForm] = useState<MedicineInput>(empty);
  const [busy, setBusy] = useState(false); const [error, setError] = useState<AppCommandError|null>(null); const [notice, setNotice] = useState<string|null>(null);
  async function load(){ setItems(await invokeCommand<MedicineDto[]>('list_medicines', { search: null, includeInactive: true })); }
  useEffect(()=>{ void load().catch(e=>setError(AppCommandError.from(e))); }, []);
  async function save(e: FormEvent){ e.preventDefault(); setBusy(true); setError(null); setNotice(null); try { await invokeCommand('upsert_medicine', { input: form }); setForm(empty); setNotice(translate(locale,'medicines.saved')); await load(); } catch(err){ setError(AppCommandError.from(err)); } finally { setBusy(false); } }
  return <div className="card"><div className="card__header"><div><h2 className="card__title">{translate(locale,'medicines.title')}</h2><p className="section-note">{translate(locale,'medicines.subtitle')}</p></div><span className="badge">{items.length}</span></div>
    {error && <div className="inline-alert" role="alert"><strong>{error.message}</strong></div>}
    {notice && <p className="success-note" role="status">{notice}</p>}
    <form onSubmit={save}><div className="form-grid">
      <label className="field"><span className="field__label">{translate(locale,'medicines.name')}</span><input value={form.displayName} onChange={(e)=>setForm({...form,displayName:e.target.value})} required /></label>
      <label className="field"><span className="field__label">{translate(locale,'medicines.generic')}</span><input value={form.genericName} onChange={(e)=>setForm({...form,genericName:e.target.value})} /></label>
      <label className="field"><span className="field__label">{translate(locale,'medicines.strength')}</span><input value={form.strength} onChange={(e)=>setForm({...form,strength:e.target.value})} /></label>
      <label className="field"><span className="field__label">{translate(locale,'medicines.form')}</span><input value={form.form} onChange={(e)=>setForm({...form,form:e.target.value})} /></label>
      <label className="field"><span className="field__label">{translate(locale,'medicines.route')}</span><input value={form.route} onChange={(e)=>setForm({...form,route:e.target.value})} /></label>
      <label className="field"><span className="field__label">{translate(locale,'medicines.defaultInstructions')}</span><input value={form.defaultInstructions} onChange={(e)=>setForm({...form,defaultInstructions:e.target.value})} /></label>
      <label className="field checkbox-field"><input type="checkbox" checked={form.isFavorite} onChange={(e)=>setForm({...form,isFavorite:e.target.checked})} /><span>{translate(locale,'medicines.favorite')}</span></label>
      <label className="field checkbox-field"><input type="checkbox" checked={form.isActive} onChange={(e)=>setForm({...form,isActive:e.target.checked})} /><span>{translate(locale,'medicines.active')}</span></label>
    </div><div className="button-row" style={{marginTop:12}}><button className="button button--primary" type="submit" disabled={busy}>{busy?translate(locale,'common.saving'):(form.id ? translate(locale,'common.save') : translate(locale,'medicines.add'))}</button>{form.id && <button type="button" className="button button--secondary" onClick={()=>setForm(empty)}>{translate(locale,'common.cancel')}</button>}</div></form>
    <div className="divider" />
    <ul className="list">{items.length===0 ? <li className="muted">{translate(locale,'common.none')}</li> : items.map(m=>(<li key={m.id}><button type="button" className="list__button" onClick={()=>setForm({id:m.id, displayName:m.displayName, genericName:m.genericName, strength:m.strength, form:m.form, route:m.route, defaultInstructions:m.defaultInstructions, isFavorite:m.isFavorite, isActive:m.isActive, notes:m.notes})}><span><strong>{m.displayName}</strong> <span className="muted">{[m.strength,m.form,m.route].filter(Boolean).join(' • ')}</span>{m.isFavorite ? <span className="badge badge--warn" style={{marginInlineStart:8}}>{translate(locale,'medicines.favorite')}</span> : null}</span><span className={`badge ${m.isActive?'badge--ok':'badge--muted'}`}>{m.isActive ? translate(locale, 'common.activeLabel') : translate(locale, 'common.inactiveLabel')}</span></button></li>))}</ul>
  </div>;
}




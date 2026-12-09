import { useEffect, useState, type FormEvent } from 'react';
import { FormField } from '../../components/FormField';
import { ErrorNotice } from '../../components/ErrorNotice';
import type {
  ClinicProfile,
  InvoicePrintSettingsDto,
  MedicineDto,
  MedicineInput,
  SecuritySettings,
  UpdateClinicProfileRequest,
} from '../../lib/contracts';
import { AppCommandError } from '../../lib/errors';
import { invokeCommand } from '../../lib/invoke';
import { translate, type Locale } from '../../lib/i18n';

interface Props {
  locale: Locale;
}

type LoadState =
  | { kind: 'loading' }
  | { kind: 'ready'; profile: ClinicProfile; security: SecuritySettings }
  | { kind: 'error'; error: AppCommandError };

export function SettingsPage({ locale }: Props) {
  const [state, setState] = useState<LoadState>({ kind: 'loading' });
  const [attempt, setAttempt] = useState(0);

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
          <PrintSettingsCard locale={locale} />
          <MedicineCatalogCard locale={locale} />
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
      <label className="field"><span className="field__label">{translate(locale, 'printSettings.invoicePaper')}</span><select value={form.invoicePaper} onChange={e=>set('invoicePaper', e.target.value)}><option value="A4">A4</option><option value="A5">A5</option><option value="Letter">Letter</option></select></label>
      <label className="field"><span className="field__label">{translate(locale, 'printSettings.marginMm')}</span><input value={form.invoiceMarginMm} onChange={e=>set('invoiceMarginMm', e.target.value)} /></label>
      <label className="field field--full"><span className="field__label">{translate(locale, 'printSettings.invoiceFooter')}</span><input value={form.invoiceFooter} onChange={e=>set('invoiceFooter', e.target.value)} /></label>
      <label className="field"><span className="field__label">{translate(locale, 'printSettings.receiptPaper')}</span><select value={form.receiptPaper} onChange={e=>set('receiptPaper', e.target.value)}><option value="A5">A5</option><option value="A4">A4</option><option value="Thermal80">Thermal 80mm</option></select></label>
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
  return <div className="card"><h2>{translate(locale,'medicines.title')}</h2><p className="muted">{translate(locale,'medicines.subtitle')}</p>
    {error && <div className="inline-alert" role="alert"><strong>{error.message}</strong></div>}
    {notice && <p className="success-note" role="status">{notice}</p>}
    <form onSubmit={save}><div className="form-grid">
      <label className="field"><span className="field__label">{translate(locale,'medicines.name')}</span><input value={form.displayName} onChange={(e)=>setForm({...form,displayName:e.target.value})} required /></label>
      <label className="field"><span className="field__label">{translate(locale,'medicines.generic')}</span><input value={form.genericName} onChange={(e)=>setForm({...form,genericName:e.target.value})} /></label>
      <label className="field"><span className="field__label">{translate(locale,'medicines.strength')}</span><input value={form.strength} onChange={(e)=>setForm({...form,strength:e.target.value})} /></label>
      <label className="field"><span className="field__label">{translate(locale,'medicines.form')}</span><input value={form.form} onChange={(e)=>setForm({...form,form:e.target.value})} /></label>
      <label className="field"><span className="field__label">{translate(locale,'medicines.route')}</span><input value={form.route} onChange={(e)=>setForm({...form,route:e.target.value})} /></label>
      <label className="field"><span className="field__label">{translate(locale,'medicines.defaultInstructions')}</span><input value={form.defaultInstructions} onChange={(e)=>setForm({...form,defaultInstructions:e.target.value})} /></label>
      <label className="field"><span className="field__label">{translate(locale,'medicines.favorite')}</span><input type="checkbox" checked={form.isFavorite} onChange={(e)=>setForm({...form,isFavorite:e.target.checked})} /></label>
      <label className="field"><span className="field__label">{translate(locale,'medicines.active')}</span><input type="checkbox" checked={form.isActive} onChange={(e)=>setForm({...form,isActive:e.target.checked})} /></label>
    </div><div className="button-row" style={{marginTop:8}}><button className="button button--primary" type="submit" disabled={busy}>{busy?translate(locale,'common.saving'):translate(locale,'medicines.add')}</button></div></form>
    <ul className="list" style={{marginTop:12}}>{items.map(m=>(<li key={m.id}><button type="button" className="list__button" onClick={()=>setForm({id:m.id, displayName:m.displayName, genericName:m.genericName, strength:m.strength, form:m.form, route:m.route, defaultInstructions:m.defaultInstructions, isFavorite:m.isFavorite, isActive:m.isActive, notes:m.notes})}><span><strong>{m.displayName}</strong> <span className="muted">{m.strength} {m.form}</span></span><span className={`badge ${m.isActive?'badge--ok':'badge--warn'}`}>{m.isActive?'active':'inactive'}</span></button></li>))}</ul>
  </div>;
}




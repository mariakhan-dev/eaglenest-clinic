import { useEffect, useState, type FormEvent } from 'react';
import { FormField } from '../../components/FormField';
import { ErrorNotice } from '../../components/ErrorNotice';
import type {
  ClinicProfile,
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

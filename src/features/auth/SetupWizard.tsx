import { useState, type FormEvent } from 'react';
import { FormField } from '../../components/FormField';
import { AppCommandError } from '../../lib/errors';
import { invokeCommand } from '../../lib/invoke';
import { translate, type Locale } from '../../lib/i18n';
import type { SessionResult } from '../../lib/contracts';

interface Props {
  locale: Locale;
  onComplete: (result: SessionResult) => void;
}

const EMPTY = {
  clinicName: '',
  clinicPhone: '',
  clinicAddress: '',
  registrationText: '',
  ownerName: '',
  username: '',
  password: '',
  passwordConfirm: '',
};

export function SetupWizard({ locale, onComplete }: Props) {
  const [values, setValues] = useState(EMPTY);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<AppCommandError | null>(null);

  function update(field: keyof typeof EMPTY, value: string) {
    setValues((current) => ({ ...current, [field]: value }));
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setSubmitting(true);
    setError(null);
    try {
      const result = await invokeCommand<SessionResult>('complete_setup', {
        request: values,
      });
      onComplete(result);
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setSubmitting(false);
    }
  }

  const fieldError = (name: string) => error?.fieldErrors?.[name];

  return (
    <main className="auth-screen">
      <form className="auth-card auth-card--wide" onSubmit={submit} noValidate>
        <header className="auth-card__header">
          <p className="eyebrow">{translate(locale, 'auth.setup.eyebrow')}</p>
          <h1>{translate(locale, 'auth.setup.title')}</h1>
          <p className="page__lede">{translate(locale, 'auth.setup.lede')}</p>
        </header>

        {error && (
          <div className="inline-alert" role="alert">
            <strong>{error.message}</strong>
            <span className="mono">{error.correlationId}</span>
          </div>
        )}

        <fieldset className="form-section">
          <legend>{translate(locale, 'auth.setup.clinicSection')}</legend>
          <div className="form-grid">
            <FormField
              label={translate(locale, 'auth.setup.clinicName')}
              htmlFor="setup-clinic-name"
              error={fieldError('clinicName')}
            >
              <input
                id="setup-clinic-name"
                value={values.clinicName}
                onChange={(event) => update('clinicName', event.target.value)}
                autoComplete="organization"
                required
              />
            </FormField>
            <FormField
              label={translate(locale, 'auth.setup.clinicPhone')}
              htmlFor="setup-clinic-phone"
              error={fieldError('clinicPhone')}
            >
              <input
                id="setup-clinic-phone"
                value={values.clinicPhone}
                onChange={(event) => update('clinicPhone', event.target.value)}
                autoComplete="tel"
                inputMode="tel"
                placeholder="+92 300 1234567"
              />
            </FormField>
            <FormField
              label={translate(locale, 'auth.setup.clinicAddress')}
              htmlFor="setup-clinic-address"
              error={fieldError('clinicAddress')}
            >
              <input
                id="setup-clinic-address"
                value={values.clinicAddress}
                onChange={(event) => update('clinicAddress', event.target.value)}
                autoComplete="street-address"
              />
            </FormField>
            <FormField
              label={translate(locale, 'auth.setup.registration')}
              htmlFor="setup-clinic-registration"
              error={fieldError('registrationText')}
            >
              <input
                id="setup-clinic-registration"
                value={values.registrationText}
                onChange={(event) => update('registrationText', event.target.value)}
              />
            </FormField>
          </div>
        </fieldset>

        <fieldset className="form-section">
          <legend>{translate(locale, 'auth.setup.ownerSection')}</legend>
          <div className="form-grid">
            <FormField
              label={translate(locale, 'auth.setup.ownerName')}
              htmlFor="setup-owner-name"
              error={fieldError('ownerName')}
            >
              <input
                id="setup-owner-name"
                value={values.ownerName}
                onChange={(event) => update('ownerName', event.target.value)}
                autoComplete="name"
                required
              />
            </FormField>
            <FormField
              label={translate(locale, 'auth.setup.username')}
              htmlFor="setup-username"
              error={fieldError('username')}
            >
              <input
                id="setup-username"
                value={values.username}
                onChange={(event) => update('username', event.target.value)}
                autoComplete="username"
                autoCapitalize="none"
                spellCheck={false}
                required
              />
            </FormField>
            <FormField
              label={translate(locale, 'auth.setup.password')}
              htmlFor="setup-password"
              error={fieldError('password')}
              hint={translate(locale, 'auth.setup.passwordHint')}
            >
              <input
                id="setup-password"
                type="password"
                value={values.password}
                onChange={(event) => update('password', event.target.value)}
                autoComplete="new-password"
                required
              />
            </FormField>
            <FormField
              label={translate(locale, 'auth.setup.passwordConfirm')}
              htmlFor="setup-password-confirm"
              error={fieldError('passwordConfirm')}
            >
              <input
                id="setup-password-confirm"
                type="password"
                value={values.passwordConfirm}
                onChange={(event) => update('passwordConfirm', event.target.value)}
                autoComplete="new-password"
                required
              />
            </FormField>
          </div>
        </fieldset>

        <button type="submit" className="button button--primary" disabled={submitting}>
          {submitting ? translate(locale, 'common.saving') : translate(locale, 'auth.setup.submit')}
        </button>
      </form>
    </main>
  );
}

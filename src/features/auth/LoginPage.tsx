import { useState, type FormEvent } from 'react';
import { FormField } from '../../components/FormField';
import { AppCommandError } from '../../lib/errors';
import { invokeCommand } from '../../lib/invoke';
import { translate, type Locale } from '../../lib/i18n';
import type { SessionResult } from '../../lib/contracts';

interface Props {
  locale: Locale;
  clinicName: string | null;
  onSignedIn: (result: SessionResult) => void;
}

export function LoginPage({ locale, clinicName, onSignedIn }: Props) {
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<AppCommandError | null>(null);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setSubmitting(true);
    setError(null);
    try {
      const result = await invokeCommand<SessionResult>('login', { username, password });
      onSignedIn(result);
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <main className="auth-screen">
      <form className="auth-card" onSubmit={submit} noValidate>
        <div className="auth-brand">
          <span className="brand__mark" aria-hidden="true">
            EN
          </span>
          <div>
            <p className="brand__name">{clinicName || translate(locale, 'app.name')}</p>
            <p className="brand__tagline">{translate(locale, 'app.subtitle')}</p>
          </div>
        </div>

        <header className="auth-card__header">
          <p className="eyebrow">{translate(locale, 'auth.login.eyebrow')}</p>
          <h1>{translate(locale, 'auth.login.title')}</h1>
          <p className="page__lede">{translate(locale, 'auth.login.lede')}</p>
        </header>

        {error && (
          <div className="inline-alert" role="alert">
            <strong>{error.message}</strong>
            <span className="mono">{error.correlationId}</span>
          </div>
        )}

        <FormField label={translate(locale, 'auth.login.username')} htmlFor="login-username">
          <input
            id="login-username"
            value={username}
            onChange={(event) => setUsername(event.target.value)}
            autoComplete="username"
            autoCapitalize="none"
            spellCheck={false}
            autoFocus
            required
          />
        </FormField>

        <FormField label={translate(locale, 'auth.login.password')} htmlFor="login-password">
          <input
            id="login-password"
            type="password"
            value={password}
            onChange={(event) => setPassword(event.target.value)}
            autoComplete="current-password"
            required
          />
        </FormField>

        <button type="submit" className="button button--primary" disabled={submitting}>
          {submitting ? translate(locale, 'common.loading') : translate(locale, 'auth.login.submit')}
        </button>
      </form>
    </main>
  );
}

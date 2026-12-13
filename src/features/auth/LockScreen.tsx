import { useState, type FormEvent } from 'react';
import { FormField } from '../../components/FormField';
import { AppCommandError } from '../../lib/errors';
import { invokeCommand } from '../../lib/invoke';
import { translate, type Locale } from '../../lib/i18n';
import { roleLabel } from '../../lib/labels';
import type { SessionResult, SessionUser } from '../../lib/contracts';

interface Props {
  locale: Locale;
  user: SessionUser;
  onUnlocked: (result: SessionResult) => void;
  onSignedOut: () => void;
}

export function LockScreen({ locale, user, onUnlocked, onSignedOut }: Props) {
  const [password, setPassword] = useState('');
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<AppCommandError | null>(null);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setSubmitting(true);
    setError(null);
    try {
      const result = await invokeCommand<SessionResult>('unlock_session', { password });
      setPassword('');
      onUnlocked(result);
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setSubmitting(false);
    }
  }

  async function signOut() {
    try {
      await invokeCommand('logout');
    } finally {
      setPassword('');
      onSignedOut();
    }
  }

  return (
    <main className="auth-screen">
      <form className="auth-card" onSubmit={submit} noValidate>
        <header className="auth-card__header">
          <p className="eyebrow">{translate(locale, 'auth.lock.eyebrow')}</p>
          <h1>{translate(locale, 'auth.lock.title')}</h1>
          <p className="page__lede">{translate(locale, 'auth.lock.lede')}</p>
        </header>

        <div className="locked-user">
          <span className="avatar" aria-hidden="true">
            {user.displayName.slice(0, 1).toUpperCase()}
          </span>
          <div>
            <strong>{user.displayName}</strong>
            <span className="muted">
              {roleLabel(locale, user.roleName)} · {user.username}
            </span>
          </div>
        </div>

        {error && (
          <div className="inline-alert" role="alert">
            <strong>{error.message}</strong>
            <span className="mono">{error.correlationId}</span>
          </div>
        )}

        <FormField label={translate(locale, 'auth.lock.password')} htmlFor="unlock-password">
          <input
            id="unlock-password"
            type="password"
            value={password}
            onChange={(event) => setPassword(event.target.value)}
            autoComplete="current-password"
            autoFocus
            required
          />
        </FormField>

        <div className="button-row">
          <button type="submit" className="button button--primary" disabled={submitting}>
            {submitting ? translate(locale, 'common.loading') : translate(locale, 'auth.lock.submit')}
          </button>
          <button type="button" className="button button--secondary" onClick={signOut}>
            {translate(locale, 'auth.lock.signOut')}
          </button>
        </div>
      </form>
    </main>
  );
}

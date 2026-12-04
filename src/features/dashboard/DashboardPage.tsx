import { useEffect, useState } from 'react';
import type { HealthSnapshot } from '../../lib/contracts';
import { AppCommandError } from '../../lib/errors';
import { invokeCommand } from '../../lib/invoke';
import { translate, type Locale } from '../../lib/i18n';
import { ErrorNotice } from '../../components/ErrorNotice';

interface Props {
  locale: Locale;
}

type LoadState =
  | { kind: 'loading' }
  | { kind: 'ready'; health: HealthSnapshot }
  | { kind: 'error'; error: AppCommandError };

export function DashboardPage({ locale }: Props) {
  const [state, setState] = useState<LoadState>({ kind: 'loading' });
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let active = true;
    setState({ kind: 'loading' });

    invokeCommand<HealthSnapshot>('app_health')
      .then((health) => {
        if (active) setState({ kind: 'ready', health });
      })
      .catch((error: unknown) => {
        if (active) setState({ kind: 'error', error: AppCommandError.from(error) });
      });

    return () => {
      active = false;
    };
  }, [attempt]);

  return (
    <div className="page">
      <header className="page__header">
        <div>
          <p className="eyebrow">{translate(locale, 'common.phaseScaffold')}</p>
          <h1>{translate(locale, 'dashboard.title')}</h1>
          <p className="page__lede">{translate(locale, 'dashboard.subtitle')}</p>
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

      {state.kind === 'ready' && <HealthPanel health={state.health} locale={locale} />}

      <Checklist locale={locale} />
    </div>
  );
}

function HealthPanel({ health, locale }: { health: HealthSnapshot; locale: Locale }) {
  const rows: Array<[string, string]> = [
    [translate(locale, 'health.status'), health.status],
    [translate(locale, 'health.version'), health.appVersion],
    [translate(locale, 'health.database'), health.database.ready ? 'ready' : 'unavailable'],
    [translate(locale, 'health.schema'), String(health.database.schema)],
    [translate(locale, 'health.migrations'), String(health.database.migrationsApplied)],
    [translate(locale, 'health.integrity'), health.database.integrity],
    [translate(locale, 'health.journal'), health.database.journalMode],
    [translate(locale, 'health.foreignKeys'), health.database.foreignKeys ? 'on' : 'off'],
    [translate(locale, 'health.busyTimeout'), `${health.database.busyTimeoutMs} ms`],
  ];

  return (
    <section className="card" aria-labelledby="health-heading">
      <div className="card__header">
        <h2 id="health-heading">{translate(locale, 'dashboard.health')}</h2>
        <span className={`badge ${health.status === 'ok' ? 'badge--ok' : 'badge--warn'}`}>
          {health.status.toUpperCase()}
        </span>
      </div>
      <dl className="health-grid">
        {rows.map(([label, value]) => (
          <div key={label}>
            <dt>{label}</dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
      <p className="muted mono">
        {translate(locale, 'dashboard.correlation')}: {health.correlationId}
      </p>
    </section>
  );
}

function Checklist({ locale }: { locale: Locale }) {
  const items = [
    translate(locale, 'dashboard.check.typedIpc'),
    translate(locale, 'dashboard.check.database'),
    translate(locale, 'dashboard.check.locale'),
    translate(locale, 'dashboard.check.capabilities'),
    translate(locale, 'dashboard.check.logging'),
  ];

  return (
    <section className="card" aria-labelledby="checklist-heading">
      <h2 id="checklist-heading">{translate(locale, 'dashboard.checklist')}</h2>
      <ul className="checklist">
        {items.map((item) => (
          <li key={item}>
            <span className="checklist__mark" aria-hidden="true">
              ✓
            </span>
            {item}
          </li>
        ))}
      </ul>
    </section>
  );
}

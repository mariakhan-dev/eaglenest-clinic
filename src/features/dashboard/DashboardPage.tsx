import { useEffect, useState } from 'react';
import { ErrorNotice } from '../../components/ErrorNotice';
import type { AuditDto, DashboardSummary } from '../../lib/contracts';
import { AppCommandError } from '../../lib/errors';
import { formatDate, formatTime } from '../../lib/format';
import { invokeCommand } from '../../lib/invoke';
import { translate, type Locale, type TranslationKey } from '../../lib/i18n';
import { canAccessRoute, type Route } from '../../lib/navPermissions';

interface Props {
  locale: Locale;
}

type LoadState =
  | { kind: 'loading' }
  | { kind: 'ready'; summary: DashboardSummary }
  | { kind: 'error'; error: AppCommandError };

function outcomeLabel(locale: Locale, outcome: AuditDto['outcome']): string {
  if (outcome === 'success') return translate(locale, 'audit.success');
  if (outcome === 'failure') return translate(locale, 'audit.failure');
  return translate(locale, 'audit.denied');
}

const QUICK_LINKS: Array<{ route: Route; label: TranslationKey; hint: TranslationKey }> = [
  { route: 'patients', label: 'nav.patients', hint: 'patients.subtitle' },
  { route: 'appointments', label: 'nav.appointments', hint: 'appointments.subtitle' },
  { route: 'billing', label: 'nav.billing', hint: 'billing.subtitle' },
  { route: 'reports', label: 'nav.reports', hint: 'reports.subtitle' },
];

export function DashboardPage({ locale }: Props) {
  const [state, setState] = useState<LoadState>({ kind: 'loading' });
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let active = true;
    setState({ kind: 'loading' });

    invokeCommand<DashboardSummary>('dashboard_summary')
      .then((summary) => {
        if (active) setState({ kind: 'ready', summary });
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
          <p className="eyebrow">{translate(locale, 'app.name')}</p>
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

      {state.kind === 'ready' && (
        <>
          <section className="stat-grid" aria-label={translate(locale, 'dashboard.title')}>
            <article className="stat">
              <span className="stat__label">{translate(locale, 'dashboard.stat.users')}</span>
              <strong className="stat__value">{state.summary.userCount}</strong>
            </article>
            <article className="stat">
              <span className="stat__label">{translate(locale, 'dashboard.stat.activeUsers')}</span>
              <strong className="stat__value">{state.summary.activeUserCount}</strong>
            </article>
            <article className="stat">
              <span className="stat__label">{translate(locale, 'dashboard.stat.owners')}</span>
              <strong className="stat__value">{state.summary.ownerCount}</strong>
            </article>
            <article className="stat">
              <span className="stat__label">
                {translate(locale, 'dashboard.stat.audit24h')}
              </span>
              <strong className="stat__value">{state.summary.auditLast24h}</strong>
            </article>
            <article className="stat">
              <span className="stat__label">{translate(locale, 'dashboard.stat.unreviewedInvestigations')}</span>
              <strong className="stat__value">{state.summary.unreviewedInvestigations}</strong>
            </article>
          </section>

          {(() => {
            const links = QUICK_LINKS.filter((link) => canAccessRoute(state.summary.user, link.route));
            if (links.length === 0) return null;
            return (
              <section className="card" aria-labelledby="quick-actions-heading">
                <div className="card__header">
                  <h2 id="quick-actions-heading">{translate(locale, 'dashboard.quickActions')}</h2>
                </div>
                <div className="quick-links">
                  {links.map((link) => (
                    <a key={link.route} className="quick-link" href={`#/${link.route}`}>
                      <span className="quick-link__title">
                        {translate(locale, link.label)}
                        <span aria-hidden="true">→</span>
                      </span>
                      <span className="muted">{translate(locale, link.hint)}</span>
                    </a>
                  ))}
                </div>
              </section>
            );
          })()}

          <section className="card" aria-labelledby="recent-heading">
            <div className="card__header">
              <h2 id="recent-heading">{translate(locale, 'dashboard.recentActivity')}</h2>
              <span className="muted">{state.summary.clinicName}</span>
            </div>

            {state.summary.recentAudit.length === 0 ? (
              <p className="muted">{translate(locale, 'dashboard.noActivity')}</p>
            ) : (
              <ul className="activity-list">
                {state.summary.recentAudit.map((entry) => (
                  <li key={entry.id} className="activity">
                    <span
                      className={`badge badge--${entry.outcome === 'success' ? 'ok' : 'warn'}`}
                    >
                      {outcomeLabel(locale, entry.outcome)}
                    </span>
                    <div className="activity__body">
                      <strong>{entry.summary}</strong>
                      <span className="muted">
                        {entry.actorName} · {entry.action}
                      </span>
                    </div>
                    <span className="muted mono activity__time">
                      {formatDate(entry.occurredAt)} {formatTime(entry.occurredAt)}
                    </span>
                  </li>
                ))}
              </ul>
            )}
          </section>

          <section className="card" aria-labelledby="meta-heading">
            <h2 id="meta-heading">{translate(locale, 'dashboard.appVersion')}</h2>
            <dl className="health-grid">
              <div>
                <dt>{translate(locale, 'dashboard.appVersion')}</dt>
                <dd>{state.summary.appVersion}</dd>
              </div>
              <div>
                <dt>{translate(locale, 'dashboard.dbSchema')}</dt>
                <dd>{state.summary.dbSchema}</dd>
              </div>
              <div>
                <dt>{translate(locale, 'dashboard.setupComplete')}</dt>
                <dd>
                  {state.summary.setupCompletedAt
                    ? formatDate(state.summary.setupCompletedAt)
                    : translate(locale, 'common.none')}
                </dd>
              </div>
            </dl>
          </section>
        </>
      )}
    </div>
  );
}

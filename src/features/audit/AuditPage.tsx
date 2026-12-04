import { useEffect, useState, type FormEvent } from 'react';
import { ErrorNotice } from '../../components/ErrorNotice';
import type { AuditDto } from '../../lib/contracts';
import { AppCommandError } from '../../lib/errors';
import { formatDate, formatTime } from '../../lib/format';
import { invokeCommand } from '../../lib/invoke';
import { translate, type Locale } from '../../lib/i18n';

interface Props {
  locale: Locale;
}

type Outcome = '' | 'success' | 'failure' | 'denied';

type LoadState =
  | { kind: 'loading' }
  | { kind: 'ready'; entries: AuditDto[] }
  | { kind: 'error'; error: AppCommandError };

function outcomeLabel(locale: Locale, outcome: AuditDto['outcome']): string {
  if (outcome === 'success') return translate(locale, 'audit.success');
  if (outcome === 'failure') return translate(locale, 'audit.failure');
  return translate(locale, 'audit.denied');
}

export function AuditPage({ locale }: Props) {
  const [state, setState] = useState<LoadState>({ kind: 'loading' });
  const [search, setSearch] = useState('');
  const [outcome, setOutcome] = useState<Outcome>('');
  const [query, setQuery] = useState({ search: '', outcome: '' as Outcome, attempt: 0 });

  useEffect(() => {
    let active = true;
    setState({ kind: 'loading' });

    invokeCommand<AuditDto[]>('list_audit', {
      search: query.search || null,
      outcome: query.outcome || null,
      limit: 100,
    })
      .then((entries) => {
        if (active) setState({ kind: 'ready', entries });
      })
      .catch((caught: unknown) => {
        if (active) setState({ kind: 'error', error: AppCommandError.from(caught) });
      });

    return () => {
      active = false;
    };
  }, [query]);

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setQuery((current) => ({ search, outcome, attempt: current.attempt + 1 }));
  }

  function clear() {
    setSearch('');
    setOutcome('');
    setQuery((current) => ({ search: '', outcome: '', attempt: current.attempt + 1 }));
  }

  return (
    <div className="page page--wide">
      <header className="page__header">
        <div>
          <p className="eyebrow">{translate(locale, 'app.name')}</p>
          <h1>{translate(locale, 'audit.title')}</h1>
          <p className="page__lede">{translate(locale, 'audit.subtitle')}</p>
        </div>
      </header>

      <form className="filter-bar" onSubmit={submit}>
        <label className="sr-only" htmlFor="audit-search">
          {translate(locale, 'common.search')}
        </label>
        <input
          id="audit-search"
          value={search}
          onChange={(event) => setSearch(event.target.value)}
          placeholder={translate(locale, 'audit.searchPlaceholder')}
        />
        <select
          aria-label={translate(locale, 'audit.outcome')}
          value={outcome}
          onChange={(event) => setOutcome(event.target.value as Outcome)}
        >
          <option value="">{translate(locale, 'audit.allOutcomes')}</option>
          <option value="success">{translate(locale, 'audit.success')}</option>
          <option value="failure">{translate(locale, 'audit.failure')}</option>
          <option value="denied">{translate(locale, 'audit.denied')}</option>
        </select>
        <button type="submit" className="button button--primary">
          {translate(locale, 'audit.filter')}
        </button>
        <button type="button" className="button button--secondary" onClick={clear}>
          {translate(locale, 'common.clear')}
        </button>
      </form>

      {state.kind === 'loading' && (
        <p className="muted" role="status">
          {translate(locale, 'common.loading')}
        </p>
      )}

      {state.kind === 'error' && (
        <ErrorNotice
          error={state.error}
          locale={locale}
          onRetry={() => setQuery((current) => ({ ...current, attempt: current.attempt + 1 }))}
        />
      )}

      {state.kind === 'ready' && (
        <section className="card" aria-labelledby="audit-heading">
          <div className="card__header">
            <h2 id="audit-heading">{translate(locale, 'audit.title')}</h2>
            <span className="muted">{state.entries.length}</span>
          </div>

          {state.entries.length === 0 ? (
            <p className="muted">{translate(locale, 'audit.empty')}</p>
          ) : (
            <div className="table-wrap">
              <table className="data-table">
                <thead>
                  <tr>
                    <th scope="col">{translate(locale, 'audit.when')}</th>
                    <th scope="col">{translate(locale, 'audit.actor')}</th>
                    <th scope="col">{translate(locale, 'audit.action')}</th>
                    <th scope="col">{translate(locale, 'audit.outcome')}</th>
                    <th scope="col">{translate(locale, 'audit.summary')}</th>
                  </tr>
                </thead>
                <tbody>
                  {state.entries.map((entry) => (
                    <tr key={entry.id}>
                      <td className="mono nowrap">
                        {formatDate(entry.occurredAt)} {formatTime(entry.occurredAt)}
                      </td>
                      <td>{entry.actorName}</td>
                      <td className="mono">{entry.action}</td>
                      <td>
                        <span
                          className={`badge badge--${entry.outcome === 'success' ? 'ok' : 'warn'}`}
                        >
                          {outcomeLabel(locale, entry.outcome)}
                        </span>
                      </td>
                      <td>
                        {entry.summary}
                        {entry.correlationId && (
                          <span className="muted mono block">{entry.correlationId}</span>
                        )}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </section>
      )}
    </div>
  );
}

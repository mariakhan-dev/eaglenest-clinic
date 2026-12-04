import type { AppCommandError } from '../lib/errors';
import { translate, type Locale } from '../lib/i18n';

interface Props {
  error: AppCommandError;
  locale: Locale;
  onRetry: () => void;
}

export function ErrorNotice({ error, locale, onRetry }: Props) {
  return (
    <section className="error-notice" role="alert" aria-live="assertive">
      <div className="error-notice__body">
        <h2>{translate(locale, 'dashboard.error')}</h2>
        <p>{error.message}</p>
        <dl className="error-notice__meta">
          <div>
            <dt>{translate(locale, 'dashboard.errorCode')}</dt>
            <dd>{error.code}</dd>
          </div>
          <div>
            <dt>{translate(locale, 'dashboard.correlation')}</dt>
            <dd>
              <code>{error.correlationId}</code>
            </dd>
          </div>
        </dl>
      </div>
      <button type="button" className="button button--secondary" onClick={onRetry}>
        {translate(locale, 'common.retry')}
      </button>
    </section>
  );
}

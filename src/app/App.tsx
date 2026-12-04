import { useEffect, useState } from 'react';
import { AppErrorBoundary } from '../components/AppErrorBoundary';
import { DashboardPage } from '../features/dashboard/DashboardPage';
import { DEFAULT_LOCALE, isRtl, translate, type Locale } from '../lib/i18n';

const LOCALE_STORAGE_KEY = 'eaglenest.locale';

const NAV_ITEMS = [
  { key: 'nav.dashboard', ready: true },
  { key: 'nav.patients', ready: false },
  { key: 'nav.appointments', ready: false },
  { key: 'nav.queue', ready: false },
  { key: 'nav.encounters', ready: false },
  { key: 'nav.prescriptions', ready: false },
  { key: 'nav.billing', ready: false },
  { key: 'nav.reports', ready: false },
  { key: 'nav.settings', ready: false },
  { key: 'nav.backup', ready: false },
  { key: 'nav.help', ready: false },
] as const;

function readStoredLocale(): Locale {
  try {
    const stored = localStorage.getItem(LOCALE_STORAGE_KEY);
    return stored === 'ur' ? 'ur' : DEFAULT_LOCALE;
  } catch {
    return DEFAULT_LOCALE;
  }
}

export function App() {
  const [locale, setLocale] = useState<Locale>(readStoredLocale);

  useEffect(() => {
    document.documentElement.lang = locale;
    document.documentElement.dir = isRtl(locale) ? 'rtl' : 'ltr';
    try {
      localStorage.setItem(LOCALE_STORAGE_KEY, locale);
    } catch {
      // A locked-down profile may reject storage; the app still works.
    }
  }, [locale]);

  return (
    <AppErrorBoundary locale={locale}>
      <div className="app-shell">
        <aside className="sidebar">
          <div className="brand">
            <span className="brand__mark" aria-hidden="true">
              EN
            </span>
            <div>
              <p className="brand__name">{translate(locale, 'app.name')}</p>
              <p className="brand__tagline">{translate(locale, 'app.subtitle')}</p>
            </div>
          </div>

          <nav className="nav" aria-label={translate(locale, 'app.name')}>
            {NAV_ITEMS.map((item) => (
              <span
                key={item.key}
                className={`nav__item ${item.ready ? 'nav__item--active' : 'nav__item--planned'}`}
                aria-current={item.ready ? 'page' : undefined}
                title={item.ready ? undefined : translate(locale, 'nav.phase2')}
              >
                {translate(locale, item.key)}
                {!item.ready && <span className="nav__soon">{translate(locale, 'nav.phase2')}</span>}
              </span>
            ))}
          </nav>
        </aside>

        <div className="workspace">
          <header className="topbar">
            <span className="topbar__status">
              <span className="dot" aria-hidden="true" />
              {translate(locale, 'common.offlineReady')}
            </span>

            <div className="locale-switch" role="group" aria-label="Language">
              <button
                type="button"
                className={`locale-switch__button ${locale === 'en' ? 'is-active' : ''}`}
                aria-pressed={locale === 'en'}
                onClick={() => setLocale('en')}
              >
                {translate(locale, 'common.english')}
              </button>
              <button
                type="button"
                className={`locale-switch__button ${locale === 'ur' ? 'is-active' : ''}`}
                aria-pressed={locale === 'ur'}
                onClick={() => setLocale('ur')}
              >
                {translate(locale, 'common.urdu')}
              </button>
            </div>
          </header>

          <main className="content">
            <DashboardPage locale={locale} />
          </main>
        </div>
      </div>
    </AppErrorBoundary>
  );
}

import { useEffect, useState } from 'react';
import { AppErrorBoundary } from '../components/AppErrorBoundary';
import { ErrorNotice } from '../components/ErrorNotice';
import { AuditPage } from '../features/audit/AuditPage';
import { LockScreen } from '../features/auth/LockScreen';
import { LoginPage } from '../features/auth/LoginPage';
import { SetupWizard } from '../features/auth/SetupWizard';
import { DashboardPage } from '../features/dashboard/DashboardPage';
import { AppointmentsPage } from '../features/appointments/AppointmentsPage';
import { FollowUpsPage } from '../features/followups/FollowUpsPage';
import { EncountersPage } from '../features/encounters/EncountersPage';
import { PatientsPage } from '../features/patients/PatientsPage';
import { QueuePage } from '../features/queue/QueuePage';
import { SettingsPage } from '../features/settings/SettingsPage';
import { HelpPage } from '../features/help/HelpPage';
import { PrescriptionsPage } from '../features/prescriptions/PrescriptionsPage';
import { InvestigationsPage } from '../features/investigations/InvestigationsPage';
import { BillingPage } from '../features/billing/BillingPage';
import { ExpensesPage } from '../features/expenses/ExpensesPage';
import { RemindersPage } from '../features/reminders/RemindersPage';
import { ReportsPage } from '../features/reports/ReportsPage';
import { UsersPage } from '../features/users/UsersPage';
import {
  type SessionResult,
  type SessionStatus,
  type SessionUser,
  type SetupStatus,
} from '../lib/contracts';
import { canAccessRoute, ROUTES, type Route } from '../lib/navPermissions';
import { AppCommandError } from '../lib/errors';
import { invokeCommand } from '../lib/invoke';
import { DEFAULT_LOCALE, isRtl, translate, type Locale, type TranslationKey } from '../lib/i18n';
import { roleLabel } from '../lib/labels';

const LOCALE_STORAGE_KEY = 'eaglenest.locale';

interface NavItem {
  key: TranslationKey;
  route?: Route;
}

type NavSection = {
  key:
    | 'nav.section.overview'
    | 'nav.section.clinic'
    | 'nav.section.clinical'
    | 'nav.section.billing'
    | 'nav.section.communication'
    | 'nav.section.insights'
    | 'nav.section.admin';
  items: NavItem[];
};

const NAV_SECTIONS: NavSection[] = [
  { key: 'nav.section.overview', items: [{ key: 'nav.dashboard', route: 'dashboard' }] },
  {
    key: 'nav.section.clinic',
    items: [
      { key: 'nav.patients', route: 'patients' },
      { key: 'nav.appointments', route: 'appointments' },
      { key: 'nav.queue', route: 'queue' },
      { key: 'nav.followups', route: 'followups' },
    ],
  },
  {
    key: 'nav.section.clinical',
    items: [
      { key: 'nav.encounters', route: 'encounters' },
      { key: 'nav.prescriptions', route: 'prescriptions' },
      { key: 'nav.investigations', route: 'investigations' },
    ],
  },
  {
    key: 'nav.section.billing',
    items: [
      { key: 'nav.billing', route: 'billing' },
      { key: 'nav.expenses', route: 'expenses' },
    ],
  },
  { key: 'nav.section.communication', items: [{ key: 'nav.reminders', route: 'reminders' }] },
  { key: 'nav.section.insights', items: [{ key: 'nav.reports', route: 'reports' }] },
  {
    key: 'nav.section.admin',
    items: [
      { key: 'nav.users', route: 'users' },
      { key: 'nav.audit', route: 'audit' },
      { key: 'nav.settings', route: 'settings' },
      { key: 'nav.backup', route: 'backup' },
      { key: 'nav.help', route: 'help' },
    ],
  },
];

function NavIcon({ route }: { route: Route | undefined }) {
  const common = { width: 16, height: 16, viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', strokeWidth: 1.8, strokeLinecap: 'round' as const, strokeLinejoin: 'round' as const, 'aria-hidden': true };
  const p = (d: string) => <path d={d} />;
  switch (route) {
    case 'dashboard': return <svg {...common}>{p('M3 10.5 12 3l9 7.5')}{p('M5 9.5V21h14V9.5')}</svg>;
    case 'patients': return <svg {...common}>{p('M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2')}<circle cx="9" cy="7" r="4" />{p('M22 21v-2a4 4 0 0 0-3-3.87')}{p('M16 3.13a4 4 0 0 1 0 7.75')}</svg>;
    case 'appointments': return <svg {...common}><rect x="3" y="4" width="18" height="18" rx="2" />{p('M16 2v4M8 2v4M3 10h18')}</svg>;
    case 'queue': return <svg {...common}>{p('M8 6h13M8 12h13M8 18h13')}{p('M3 6h.01M3 12h.01M3 18h.01')}</svg>;
    case 'followups': return <svg {...common}><circle cx="12" cy="12" r="9" />{p('M12 7v5l3 3')}</svg>;
    case 'encounters': return <svg {...common}>{p('M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z')}{p('M14 2v6h6M16 13H8M16 17H8')}</svg>;
    case 'prescriptions': return <svg {...common}>{p('M9 3h6l1 2h3v16H5V5h3z')}{p('M9 3v2h6V3M9 14h6M12 11v6')}</svg>;
    case 'investigations': return <svg {...common}>{p('M9 3H5a2 2 0 0 0-2 2v4h6zM9 15H3v4a2 2 0 0 0 2 2h4zM15 3h4a2 2 0 0 1 2 2v4h-6zM15 15h6v4a2 2 0 0 1-2 2h-4z')}</svg>;
    case 'billing': return <svg {...common}><rect x="2" y="5" width="20" height="14" rx="2" />{p('M2 10h20')}</svg>;
    case 'expenses': return <svg {...common}>{p('M12 2v20M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6')}</svg>;
    case 'reminders': return <svg {...common}>{p('M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z')}</svg>;
    case 'reports': return <svg {...common}>{p('M3 3v18h18')}{p('M18 9l-5 5-4-4-3 3')}</svg>;
    case 'users': return <svg {...common}>{p('M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2')}<circle cx="9" cy="7" r="4" />{p('M23 21v-2a4 4 0 0 0-3-3.87')}{p('M16 3.13a4 4 0 0 1 0 7.75')}</svg>;
    case 'audit': return <svg {...common}>{p('M12 22s8-4 8-10V7l-8-3-8 3v5c0 6 8 10 8 10z')}{p('m9 12 2 2 4-4')}</svg>;
    case 'settings': return <svg {...common}><circle cx="12" cy="12" r="3" />{p('M19.4 15a1 1 0 0 0 .2 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1 1 0 0 0-1.8.2 1 1 0 0 0-.2.6V21a2 2 0 0 1-4 0v-.1a1 1 0 0 0-1.8-.2 1 1 0 0 0-1.8.2l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1 1 0 0 0-.2-1.8 1 1 0 0 0-.6-.2H3a2 2 0 0 1 0-4h.1a1 1 0 0 0 .2-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1 1 0 0 0 1.8-.2 1 1 0 0 0 .2-.6V3a2 2 0 0 1 4 0v.1a1 1 0 0 0 1.8.2 1 1 0 0 0 1.8-.2l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1 1 0 0 0 .2 1.8 1 1 0 0 0 .6.2H21a2 2 0 0 1 0 4h-.1a1 1 0 0 0-.2.6z')}</svg>;
    case 'backup': return <svg {...common}>{p('M4 7v10c0 2 3.6 3 8 3s8-1 8-3V7')}{p('M4 7c0 2 3.6 3 8 3s8-1 8-3')}{p('M4 7c0-2 3.6-3 8-3s8 1 8 3')}{p('M4 12c0 2 3.6 3 8 3s8-1 8-3')}</svg>;
    case 'help': return <svg {...common}><circle cx="12" cy="12" r="10" />{p('M9.1 9a3 3 0 0 1 5.8 1c0 2-3 2-3 4')}{p('M12 17h.01')}</svg>;
    default: return <svg {...common}><circle cx="12" cy="12" r="9" /></svg>;
  }
}

type Gate =
  | { kind: 'loading' }
  | { kind: 'setup'; clinicName: string | null }
  | { kind: 'login'; clinicName: string | null }
  | { kind: 'locked'; user: SessionUser; inactivityMinutes: number }
  | { kind: 'ready'; user: SessionUser; inactivityMinutes: number }
  | { kind: 'error'; error: AppCommandError };

function readStoredLocale(): Locale {
  try {
    const stored = localStorage.getItem(LOCALE_STORAGE_KEY);
    return stored === 'ur' ? 'ur' : DEFAULT_LOCALE;
  } catch {
    return DEFAULT_LOCALE;
  }
}

function isRoute(value: string): value is Route {
  return (ROUTES as readonly string[]).includes(value);
}

function readRoute(): Route {
  const hash = window.location.hash.replace(/^#\/?/, '');
  return isRoute(hash) ? hash : 'dashboard';
}

async function resolveGate(): Promise<Gate> {
  const status = await invokeCommand<SessionStatus>('session_status');
  if (status.authenticated && status.user) {
    return status.locked
      ? { kind: 'locked', user: status.user, inactivityMinutes: status.inactivityMinutes }
      : { kind: 'ready', user: status.user, inactivityMinutes: status.inactivityMinutes };
  }

  const setup = await invokeCommand<SetupStatus>('setup_status');
  return setup.needsSetup
    ? { kind: 'setup', clinicName: setup.clinicName }
    : { kind: 'login', clinicName: setup.clinicName };
}

export function App() {
  const [locale, setLocale] = useState<Locale>(readStoredLocale);
  const [gate, setGate] = useState<Gate>({ kind: 'loading' });
  const [route, setRoute] = useState<Route>(readRoute);
  const [reloadKey, setReloadKey] = useState(0);
  const [sidebarCollapsed, setSidebarCollapsed] = useState<boolean>(() => {
    try { return localStorage.getItem('en.sidebarCollapsed') === '1'; } catch { return false; }
  });

  useEffect(() => {
    try { localStorage.setItem('en.sidebarCollapsed', sidebarCollapsed ? '1' : '0'); } catch {}
  }, [sidebarCollapsed]);

  useEffect(() => {
    document.documentElement.lang = locale;
    document.documentElement.dir = isRtl(locale) ? 'rtl' : 'ltr';
    try {
      localStorage.setItem(LOCALE_STORAGE_KEY, locale);
    } catch {
      // A locked-down profile may reject storage; the app still works.
    }
  }, [locale]);

  useEffect(() => {
    let active = true;
    setGate({ kind: 'loading' });

    resolveGate()
      .then((next) => {
        if (active) setGate(next);
      })
      .catch((error: unknown) => {
        if (active) setGate({ kind: 'error', error: AppCommandError.from(error) });
      });

    return () => {
      active = false;
    };
  }, [reloadKey]);

  useEffect(() => {
    function onHashChange() {
      setRoute(readRoute());
    }
    window.addEventListener('hashchange', onHashChange);
    return () => window.removeEventListener('hashchange', onHashChange);
  }, []);

  useEffect(() => {
    if (gate.kind !== 'ready') return;
    const minutes = Math.max(1, gate.inactivityMinutes);

    let timer = 0;
    const reset = () => {
      window.clearTimeout(timer);
      timer = window.setTimeout(() => {
        void invokeCommand('lock_session', { reason: 'inactivity' }).catch(() => undefined);
        setGate((current) =>
          current.kind === 'ready'
            ? {
                kind: 'locked',
                user: current.user,
                inactivityMinutes: current.inactivityMinutes,
              }
            : current,
        );
      }, minutes * 60_000);
    };

    const events = ['pointerdown', 'keydown', 'wheel', 'touchstart'] as const;
    for (const event of events) {
      window.addEventListener(event, reset, { passive: true });
    }
    reset();

    return () => {
      window.clearTimeout(timer);
      for (const event of events) {
        window.removeEventListener(event, reset);
      }
    };
  }, [gate]);

  useEffect(() => {
    if (gate.kind !== 'ready') return;
    let active = true;

    const check = async () => {
      try {
        const status = await invokeCommand<SessionStatus>('session_status');
        if (!active) return;
        if (!status.authenticated || !status.user) {
          setReloadKey((value) => value + 1);
          return;
        }
        if (status.locked) {
          setGate({
            kind: 'locked',
            user: status.user,
            inactivityMinutes: status.inactivityMinutes,
          });
        }
      } catch {
        // Keep the shell; the next business command will surface a safe error.
      }
    };

    const timer = window.setInterval(() => void check(), 30_000);
    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, [gate.kind]);

  function applySession(result: SessionResult) {
    setGate({
      kind: 'ready',
      user: result.session,
      inactivityMinutes: result.inactivityMinutes,
    });
    const r = readRoute();
    if (!canAccessRoute(result.session, r)) {
      navigate('dashboard');
    }
  }

  function navigate(next: Route) {
    if (window.location.hash === `#/${next}`) {
      setRoute(next);
    } else {
      window.location.hash = `#/${next}`;
    }
  }

  async function lock(reason: 'manual' | 'inactivity') {
    try {
      await invokeCommand('lock_session', { reason });
    } catch {
      // A lock request must never leave the UI unlocked just because the
      // audit write failed; the Rust session is locked independently.
    }
    setGate((current) =>
      current.kind === 'ready'
        ? { kind: 'locked', user: current.user, inactivityMinutes: current.inactivityMinutes }
        : current,
    );
  }

  async function signOut() {
    try {
      await invokeCommand('logout');
    } finally {
      setReloadKey((value) => value + 1);
    }
  }

  return (
    <AppErrorBoundary locale={locale}>
      {gate.kind === 'loading' && (
        <main className="auth-screen">
          <p className="muted" role="status">
            {translate(locale, 'common.loading')}
          </p>
        </main>
      )}

      {gate.kind === 'error' && (
        <main className="auth-screen">
          <div className="auth-card">
            <ErrorNotice
              error={gate.error}
              locale={locale}
              onRetry={() => setReloadKey((value) => value + 1)}
            />
          </div>
        </main>
      )}

      {gate.kind === 'setup' && (
        <SetupWizard locale={locale} onComplete={applySession} />
      )}

      {gate.kind === 'login' && (
        <LoginPage locale={locale} clinicName={gate.clinicName} onSignedIn={applySession} />
      )}

      {gate.kind === 'locked' && (
        <LockScreen
          locale={locale}
          user={gate.user}
          onUnlocked={applySession}
          onSignedOut={() => setReloadKey((value) => value + 1)}
        />
      )}

      {gate.kind === 'ready' && (
        <div className={`app-shell ${sidebarCollapsed ? 'app-shell--collapsed' : ''}`}>
          <a className="skip-link" href="#main-content">
            {translate(locale, 'common.skipToContent')}
          </a>
          <aside className={`sidebar ${sidebarCollapsed ? 'sidebar--collapsed' : ''}`}>
            <div className="brand">
              <span className="brand__mark" aria-hidden="true">
                EN
              </span>
              <div className="brand__text">
                <p className="brand__name">{translate(locale, 'app.name')}</p>
                <p className="brand__tagline">{translate(locale, 'app.subtitle')}</p>
              </div>
              <button
                type="button"
                className="sidebar__toggle"
                aria-label={translate(locale, sidebarCollapsed ? 'nav.expandSidebar' : 'nav.collapseSidebar')}
                aria-expanded={!sidebarCollapsed}
                title={translate(locale, sidebarCollapsed ? 'nav.expandSidebar' : 'nav.collapseSidebar')}
                onClick={() => setSidebarCollapsed((v) => !v)}
              >
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                  {sidebarCollapsed ? <path d="m9 18 6-6-6-6" /> : <path d="m15 18-6-6 6-6" />}
                </svg>
              </button>
            </div>

            <nav className="nav" aria-label={translate(locale, 'app.name')}>
              {NAV_SECTIONS.map((section) => (
                <div className="nav__section" key={section.key}>
                  <p className="nav__section-label">{translate(locale, section.key)}</p>
                  {section.items.map((item) => {
                    const allowed = item.route !== undefined && canAccessRoute(gate.user, item.route);
                    if (!allowed) {
                      return (
                        <span key={item.key} className="nav__item nav__item--planned" aria-disabled="true" title={translate(locale, item.key)}>
                          <span className="nav__icon"><NavIcon route={item.route} /></span>
                          <span className="nav__label">{translate(locale, item.key)}</span>
                          <span className="nav__soon">{translate(locale, 'nav.noAccess')}</span>
                        </span>
                      );
                    }

                    const routeKey = item.route as Route;
                    const active = route === routeKey;
                    return (
                      <button
                        key={item.key}
                        type="button"
                        className={`nav__item nav__item--button ${active ? 'nav__item--active' : ''}`}
                        aria-current={active ? 'page' : undefined}
                        title={translate(locale, item.key)}
                        onClick={() => navigate(routeKey)}
                      >
                        <span className="nav__icon"><NavIcon route={item.route} /></span>
                        <span className="nav__label">{translate(locale, item.key)}</span>
                      </button>
                    );
                  })}
                </div>
              ))}
            </nav>
          </aside>

          <div className="workspace">
            <header className="topbar">
              <span className="topbar__status">{translate(locale, 'common.offlineCapable')}</span>

              <div className="topbar__right">
                <div className="user-chip">
                  <span className="avatar" aria-hidden="true">
                    {gate.user.displayName.slice(0, 1).toUpperCase()}
                  </span>
                  <div className="user-chip__text">
                    <strong>{gate.user.displayName}</strong>
                    <span className="muted">{roleLabel(locale, gate.user.roleKey)}</span>
                  </div>
                </div>

                <button
                  type="button"
                  className="button button--small button--secondary"
                  onClick={() => void lock('manual')}
                >
                  {translate(locale, 'auth.lockNow')}
                </button>
                <button
                  type="button"
                  className="button button--small button--secondary"
                  onClick={() => void signOut()}
                >
                  {translate(locale, 'common.signOut')}
                </button>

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
              </div>
            </header>

            <main className="content" id="main-content" tabIndex={-1}>
              {!canAccessRoute(gate.user, route) ? (
                <section className="card">
                  <h1>{translate(locale, 'error.permissionTitle')}</h1>
                  <p className="muted">{translate(locale, 'error.permissionBody')}</p>
                </section>
              ) : route === 'dashboard' ? (
                <DashboardPage locale={locale} />
              ) : route === 'patients' ? (
                <PatientsPage locale={locale} />
              ) : route === 'appointments' ? (
                <AppointmentsPage locale={locale} />
              ) : route === 'queue' ? (
                <QueuePage locale={locale} />
              ) : route === 'followups' ? (
                <FollowUpsPage locale={locale} />
              ) : route === 'encounters' ? (
                <EncountersPage locale={locale} />
              ) : route === 'prescriptions' ? (
                <PrescriptionsPage locale={locale} />
              ) : route === 'investigations' ? (
                <InvestigationsPage locale={locale} />
              ) : route === 'billing' ? (
                <BillingPage sessionUser={gate.user} locale={locale} />
              ) : route === 'expenses' ? (
                <ExpensesPage sessionUser={gate.user} locale={locale} />
              ) : route === 'reminders' ? (
                <RemindersPage sessionUser={gate.user} locale={locale} />
              ) : route === 'reports' ? (
                <ReportsPage sessionUser={gate.user} locale={locale} />
              ) : route === 'users' ? (
                <UsersPage locale={locale} />
              ) : route === 'audit' ? (
                <AuditPage locale={locale} />
              ) : route === 'backup' ? (
                <SettingsPage locale={locale} focus="backup" />
              ) : route === 'help' ? (
                <HelpPage locale={locale} />
              ) : (
                <SettingsPage locale={locale} />
              )}
            </main>
          </div>
        </div>
      )}
    </AppErrorBoundary>
  );
}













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
  canViewBilling,
  canViewExpenses,
  canViewReminders,
  hasPermission,
  PERMISSIONS,
  type SessionResult,
  type SessionStatus,
  type SessionUser,
  type SetupStatus,
} from '../lib/contracts';
import { AppCommandError } from '../lib/errors';
import { invokeCommand } from '../lib/invoke';
import { DEFAULT_LOCALE, isRtl, translate, type Locale, type TranslationKey } from '../lib/i18n';
import { roleLabel } from '../lib/labels';

const LOCALE_STORAGE_KEY = 'eaglenest.locale';

const ROUTES = ['dashboard', 'patients', 'appointments', 'queue', 'followups', 'encounters', 'prescriptions', 'investigations', 'billing', 'expenses', 'reminders', 'reports', 'users', 'audit', 'settings', 'backup', 'help'] as const;
type Route = (typeof ROUTES)[number];

const ROUTE_PERMISSION: Record<Route, string> = {
  dashboard: PERMISSIONS.dashboardView,
  patients: PERMISSIONS.patientsView,
  appointments: PERMISSIONS.appointmentsManage,
  queue: PERMISSIONS.queueManage,
  followups: PERMISSIONS.appointmentsManage,
  encounters: PERMISSIONS.encountersCreate,
  prescriptions: PERMISSIONS.prescriptionsCreate,
  investigations: PERMISSIONS.investigationsManage,
  billing: PERMISSIONS.billingManage,
  expenses: PERMISSIONS.expensesManage,
  reminders: PERMISSIONS.remindersManage,
  reports: 'reports.view',
  users: PERMISSIONS.usersManage,
  audit: PERMISSIONS.auditView,
  settings: PERMISSIONS.settingsManage,
  backup: PERMISSIONS.settingsManage,
  help: PERMISSIONS.dashboardView,
};

function canAccessRoute(user: SessionUser | null, route: Route): boolean {
  if (!user) return false;
  if (route === 'billing') return canViewBilling(user);
  if (route === 'expenses') return canViewExpenses(user);
  if (route === 'reminders') return canViewReminders(user);
  if (route === 'reports') return hasPermission(user, 'reports.view') || hasPermission(user, 'reports.finance');
  return hasPermission(user, ROUTE_PERMISSION[route]);
}


interface NavItem {
  key: TranslationKey;
  route?: Route;
}

const NAV_ITEMS: NavItem[] = [
  { key: 'nav.dashboard', route: 'dashboard' },
  { key: 'nav.patients', route: 'patients' },
  { key: 'nav.appointments', route: 'appointments' },
  { key: 'nav.queue', route: 'queue' },
  { key: 'nav.followups', route: 'followups' },
  { key: 'nav.encounters', route: 'encounters' },
  { key: 'nav.prescriptions', route: 'prescriptions' },
  { key: 'nav.investigations', route: 'investigations' },
  { key: 'nav.billing', route: 'billing' },
  { key: 'nav.expenses', route: 'expenses' },
  { key: 'nav.reminders', route: 'reminders' },
  { key: 'nav.reports', route: 'reports' },
  { key: 'nav.users', route: 'users' },
  { key: 'nav.audit', route: 'audit' },
  { key: 'nav.settings', route: 'settings' },
  { key: 'nav.backup', route: 'backup' },
  { key: 'nav.help', route: 'help' },
];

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
        <div className="app-shell">
          <a className="skip-link" href="#main-content">
            {translate(locale, 'common.skipToContent')}
          </a>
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
              {NAV_ITEMS.map((item) => {
                const allowed = item.route !== undefined && canAccessRoute(gate.user, item.route);
                if (!allowed) {
                  return (
                    <span key={item.key} className="nav__item nav__item--planned">
                      {translate(locale, item.key)}
                      <span className="nav__soon">{translate(locale, 'nav.noAccess')}</span>
                    </span>
                  );
                }

                const routeKey = item.route as Route;
                return (
                  <button
                    key={item.key}
                    type="button"
                    className={`nav__item nav__item--button ${
                      route === routeKey ? 'nav__item--active' : ''
                    }`}
                    aria-current={route === routeKey ? 'page' : undefined}
                    onClick={() => navigate(routeKey)}
                  >
                    {translate(locale, item.key)}
                  </button>
                );
              })}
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













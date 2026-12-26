import {
  canViewBilling,
  canViewExpenses,
  canViewReminders,
  hasPermission,
  PERMISSIONS,
  type SessionUser,
} from './contracts';

export const ROUTES = [
  'dashboard', 'patients', 'appointments', 'queue', 'followups', 'encounters',
  'prescriptions', 'investigations', 'billing', 'expenses', 'reminders',
  'reports', 'users', 'audit', 'settings', 'backup', 'help',
] as const;

export type Route = (typeof ROUTES)[number];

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

export function canAccessRoute(user: SessionUser | null, route: Route): boolean {
  if (!user) return false;
  if (route === 'billing') return canViewBilling(user);
  if (route === 'expenses') return canViewExpenses(user);
  if (route === 'reminders') return canViewReminders(user);
  if (route === 'reports') return hasPermission(user, 'reports.view') || hasPermission(user, 'reports.finance');
  return hasPermission(user, ROUTE_PERMISSION[route]);
}

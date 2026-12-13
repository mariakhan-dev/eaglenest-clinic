import { useEffect, useState, type FormEvent } from 'react';
import { FormField } from '../../components/FormField';
import type { CreateUserRequest, RoleDto, UserDto } from '../../lib/contracts';
import { AppCommandError } from '../../lib/errors';
import { formatDate } from '../../lib/format';
import { invokeCommand } from '../../lib/invoke';
import { translate, type Locale } from '../../lib/i18n';
import { roleLabel } from '../../lib/labels';

interface Props {
  locale: Locale;
}

type Mode =
  | { kind: 'none' }
  | { kind: 'create' }
  | { kind: 'reset'; user: UserDto };

const EMPTY_CREATE: CreateUserRequest = {
  username: '',
  displayName: '',
  roleKey: '',
  password: '',
  passwordConfirm: '',
};

export function UsersPage({ locale }: Props) {
  const [users, setUsers] = useState<UserDto[]>([]);
  const [roles, setRoles] = useState<RoleDto[]>([]);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<AppCommandError | null>(null);
  const [actionError, setActionError] = useState<AppCommandError | null>(null);
  const [mode, setMode] = useState<Mode>({ kind: 'none' });
  const [reloadKey, setReloadKey] = useState(0);

  useEffect(() => {
    let active = true;
    setLoading(true);
    setLoadError(null);

    Promise.all([
      invokeCommand<UserDto[]>('list_users'),
      invokeCommand<RoleDto[]>('list_roles'),
    ])
      .then(([userRows, roleRows]) => {
        if (!active) return;
        setUsers(userRows);
        setRoles(roleRows);
      })
      .catch((caught: unknown) => {
        if (active) setLoadError(AppCommandError.from(caught));
      })
      .finally(() => {
        if (active) setLoading(false);
      });

    return () => {
      active = false;
    };
  }, [reloadKey]);

  function refresh() {
    setReloadKey((value) => value + 1);
  }

  async function toggleActive(user: UserDto) {
    setActionError(null);
    try {
      await invokeCommand('set_user_active', { userId: user.id, active: !user.isActive });
      refresh();
    } catch (caught) {
      setActionError(AppCommandError.from(caught));
    }
  }

  return (
    <div className="page">
      <header className="page__header page__header--row">
        <div>
          <p className="eyebrow">{translate(locale, 'app.name')}</p>
          <h1>{translate(locale, 'users.title')}</h1>
          <p className="page__lede">{translate(locale, 'users.subtitle')}</p>
        </div>
        <button
          type="button"
          className="button button--primary"
          onClick={() => setMode({ kind: 'create' })}
        >
          {translate(locale, 'users.create')}
        </button>
      </header>

      {loadError && (
        <div className="inline-alert" role="alert">
          <strong>{loadError.message}</strong>
          <span className="mono">{loadError.correlationId}</span>
          <button type="button" className="button button--secondary" onClick={refresh}>
            {translate(locale, 'common.retry')}
          </button>
        </div>
      )}

      {mode.kind === 'create' && (
        <CreateUserCard
          locale={locale}
          roles={roles}
          onCancel={() => setMode({ kind: 'none' })}
          onCreated={() => {
            setMode({ kind: 'none' });
            refresh();
          }}
        />
      )}

      {mode.kind === 'reset' && (
        <ResetPasswordCard
          locale={locale}
          user={mode.user}
          onCancel={() => setMode({ kind: 'none' })}
          onSaved={() => setMode({ kind: 'none' })}
        />
      )}

      <section className="card" aria-labelledby="accounts-heading">
        <div className="card__header">
          <h2 id="accounts-heading">{translate(locale, 'users.accounts')}</h2>
          <span className="muted">{users.length}</span>
        </div>

        {actionError && (
          <div className="inline-alert" role="alert">
            <strong>{actionError.message}</strong>
            <span className="mono">{actionError.correlationId}</span>
          </div>
        )}

        {loading ? (
          <p className="muted" role="status">
            {translate(locale, 'common.loading')}
          </p>
        ) : users.length === 0 ? (
          <p className="muted">{translate(locale, 'users.empty')}</p>
        ) : (
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th scope="col">{translate(locale, 'users.displayName')}</th>
                  <th scope="col">{translate(locale, 'users.role')}</th>
                  <th scope="col">{translate(locale, 'users.status')}</th>
                  <th scope="col">{translate(locale, 'users.lastLogin')}</th>
                  <th scope="col">{translate(locale, 'common.actions')}</th>
                </tr>
              </thead>
              <tbody>
                {users.map((user) => (
                  <tr key={user.id}>
                    <td>
                      <strong>{user.displayName}</strong>
                      <span className="muted block">{user.username}</span>
                    </td>
                    <td>
                      {roleLabel(locale, user.roleKey)}
                      {user.isOwner && <span className="badge badge--ok block">{translate(locale, 'roles.owner')}</span>}
                    </td>
                    <td>
                      <span className={`badge ${user.isActive ? 'badge--ok' : 'badge--warn'}`}>
                        {user.isActive
                          ? translate(locale, 'common.active')
                          : translate(locale, 'common.inactive')}
                      </span>
                    </td>
                    <td className="mono">
                      {user.lastLoginAt
                        ? formatDate(user.lastLoginAt)
                        : translate(locale, 'common.never')}
                    </td>
                    <td>
                      <div className="table-actions">
                        <button
                          type="button"
                          className="button button--small button--secondary"
                          onClick={() => setMode({ kind: 'reset', user })}
                        >
                          {translate(locale, 'users.resetPassword')}
                        </button>
                        <button
                          type="button"
                          className="button button--small button--secondary"
                          onClick={() => toggleActive(user)}
                        >
                          {user.isActive
                            ? translate(locale, 'users.disable')
                            : translate(locale, 'users.enable')}
                        </button>
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>

      <section className="card" aria-labelledby="roles-heading">
        <h2 id="roles-heading">{translate(locale, 'users.roles')}</h2>
        <div className="role-grid">
          {roles.map((role) => (
            <article key={role.id} className="role-card">
              <div>
                <strong>{role.name}</strong>
                <span className="muted mono block">{role.key}</span>
              </div>
              <p className="muted">{role.description}</p>
              <span className="badge badge--neutral">
                {role.permissions.length} {translate(locale, 'users.permissions')}
              </span>
            </article>
          ))}
        </div>
        <p className="muted">{translate(locale, 'users.ownerNote')}</p>
      </section>
    </div>
  );
}

interface CreateProps {
  locale: Locale;
  roles: RoleDto[];
  onCancel: () => void;
  onCreated: () => void;
}

function CreateUserCard({ locale, roles, onCancel, onCreated }: CreateProps) {
  const [values, setValues] = useState<CreateUserRequest>(EMPTY_CREATE);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<AppCommandError | null>(null);

  function update(field: keyof CreateUserRequest, value: string) {
    setValues((current) => ({ ...current, [field]: value }));
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setSubmitting(true);
    setError(null);
    try {
      await invokeCommand('create_user', { request: values });
      onCreated();
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setSubmitting(false);
    }
  }

  const fieldError = (name: string) => error?.fieldErrors?.[name];

  return (
    <form className="card" onSubmit={submit} noValidate>
      <div className="card__header">
        <h2>{translate(locale, 'users.addTitle')}</h2>
        <button type="button" className="button button--small button--secondary" onClick={onCancel}>
          {translate(locale, 'common.cancel')}
        </button>
      </div>

      {error && (
        <div className="inline-alert" role="alert">
          <strong>{error.message}</strong>
          <span className="mono">{error.correlationId}</span>
        </div>
      )}

      <div className="form-grid">
        <FormField
          label={translate(locale, 'users.displayName')}
          htmlFor="new-display-name"
          error={fieldError('displayName')}
        >
          <input
            id="new-display-name"
            value={values.displayName}
            onChange={(event) => update('displayName', event.target.value)}
            required
          />
        </FormField>
        <FormField
          label={translate(locale, 'users.username')}
          htmlFor="new-username"
          error={fieldError('username')}
        >
          <input
            id="new-username"
            value={values.username}
            onChange={(event) => update('username', event.target.value)}
            autoCapitalize="none"
            spellCheck={false}
            required
          />
        </FormField>
        <FormField
          label={translate(locale, 'users.role')}
          htmlFor="new-role"
          error={fieldError('roleKey')}
        >
          <select
            id="new-role"
            value={values.roleKey}
            onChange={(event) => update('roleKey', event.target.value)}
            required
          >
            <option value="">{translate(locale, 'users.selectRole')}</option>
            {roles.map((role) => (
              <option key={role.id} value={role.key}>
                {role.name}
              </option>
            ))}
          </select>
        </FormField>
        <FormField
          label={translate(locale, 'users.newPassword')}
          htmlFor="new-user-password"
          error={fieldError('password')}
          hint={translate(locale, 'auth.setup.passwordHint')}
        >
          <input
            id="new-user-password"
            type="password"
            value={values.password}
            onChange={(event) => update('password', event.target.value)}
            autoComplete="new-password"
            required
          />
        </FormField>
        <FormField
          label={translate(locale, 'auth.setup.passwordConfirm')}
          htmlFor="new-user-password-confirm"
          error={fieldError('passwordConfirm')}
        >
          <input
            id="new-user-password-confirm"
            type="password"
            value={values.passwordConfirm}
            onChange={(event) => update('passwordConfirm', event.target.value)}
            autoComplete="new-password"
            required
          />
        </FormField>
      </div>

      <div className="button-row">
        <button type="submit" className="button button--primary" disabled={submitting}>
          {submitting ? translate(locale, 'common.creating') : translate(locale, 'common.create')}
        </button>
      </div>
    </form>
  );
}

interface ResetProps {
  locale: Locale;
  user: UserDto;
  onCancel: () => void;
  onSaved: () => void;
}

function ResetPasswordCard({ locale, user, onCancel, onSaved }: ResetProps) {
  const [password, setPassword] = useState('');
  const [confirm, setConfirm] = useState('');
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [mismatch, setMismatch] = useState(false);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (password !== confirm) {
      setMismatch(true);
      return;
    }
    setMismatch(false);
    setSubmitting(true);
    setError(null);
    try {
      await invokeCommand('reset_user_password', {
        userId: user.id,
        newPassword: password,
      });
      onSaved();
    } catch (caught) {
      setError(AppCommandError.from(caught));
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <form className="card" onSubmit={submit} noValidate>
      <div className="card__header">
        <h2>
          {translate(locale, 'users.resetFor')} {user.displayName}
        </h2>
        <button type="button" className="button button--small button--secondary" onClick={onCancel}>
          {translate(locale, 'common.cancel')}
        </button>
      </div>

      {error && (
        <div className="inline-alert" role="alert">
          <strong>{error.message}</strong>
          <span className="mono">{error.correlationId}</span>
        </div>
      )}

      <div className="form-grid">
        <FormField
          label={translate(locale, 'users.newPassword')}
          htmlFor="reset-password"
          error={error?.fieldErrors?.['newPassword']}
          hint={translate(locale, 'auth.setup.passwordHint')}
        >
          <input
            id="reset-password"
            type="password"
            value={password}
            onChange={(event) => setPassword(event.target.value)}
            autoComplete="new-password"
            required
          />
        </FormField>
        <FormField
          label={translate(locale, 'auth.setup.passwordConfirm')}
          htmlFor="reset-password-confirm"
          error={mismatch ? translate(locale, 'auth.setup.passwordConfirm') : undefined}
        >
          <input
            id="reset-password-confirm"
            type="password"
            value={confirm}
            onChange={(event) => setConfirm(event.target.value)}
            autoComplete="new-password"
            required
          />
        </FormField>
      </div>

      <div className="button-row">
        <button type="submit" className="button button--primary" disabled={submitting}>
          {submitting ? translate(locale, 'common.saving') : translate(locale, 'common.save')}
        </button>
      </div>
    </form>
  );
}

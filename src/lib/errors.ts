/**
 * Stable wire error returned by Rust commands.
 *
 * The UI must show `message` plus the correlation id, never raw SQL paths or
 * internal error strings. Field errors are safe, user-facing validation hints.
 */
export interface CommandErrorPayload {
  schemaVersion: number;
  code: string;
  message: string;
  retryable: boolean;
  correlationId: string;
  fieldErrors?: Record<string, string>;
}

export class AppCommandError extends Error {
  readonly code: string;
  readonly retryable: boolean;
  readonly correlationId: string;
  readonly fieldErrors?: Record<string, string>;

  constructor(payload: CommandErrorPayload) {
    super(payload.message);
    this.name = 'AppCommandError';
    this.code = payload.code;
    this.retryable = payload.retryable;
    this.correlationId = payload.correlationId;
    this.fieldErrors = payload.fieldErrors;
  }

  static from(value: unknown): AppCommandError {
    if (value instanceof AppCommandError) return value;
    if (isCommandErrorPayload(value)) return new AppCommandError(value);
    return new AppCommandError({
      schemaVersion: 1,
      code: 'UNEXPECTED_UI_ERROR',
      message: 'Something went wrong. Please try again.',
      retryable: true,
      correlationId: 'ui-unknown',
    });
  }
}

export function isCommandErrorPayload(value: unknown): value is CommandErrorPayload {
  if (!value || typeof value !== 'object') return false;
  const candidate = value as Record<string, unknown>;
  return (
    typeof candidate.code === 'string' &&
    typeof candidate.message === 'string' &&
    typeof candidate.correlationId === 'string' &&
    typeof candidate.retryable === 'boolean'
  );
}

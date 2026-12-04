import { Component, type ErrorInfo, type ReactNode } from 'react';
import { translate, type Locale } from '../lib/i18n';

interface Props {
  children: ReactNode;
  locale: Locale;
}

interface State {
  crashed: boolean;
}

/**
 * Last-resort boundary. The fallback must never show a stack trace, SQL, or
 * file paths; detailed diagnostics belong in the local redacted log.
 */
export class AppErrorBoundary extends Component<Props, State> {
  state: State = { crashed: false };

  static getDerivedStateFromError(): State {
    return { crashed: true };
  }

  componentDidCatch(error: Error, info: ErrorInfo): void {
    // Phase 1 has no frontend log bridge yet; keep the console detail in dev
    // builds only and rely on the Rust log for production diagnostics.
    if (import.meta.env.DEV) {
      console.error('Unhandled UI error', error, info.componentStack);
    }
  }

  render(): ReactNode {
    if (!this.state.crashed) return this.props.children;

    return (
      <main className="fatal-screen" role="alert">
        <div className="fatal-card">
          <h1>{translate(this.props.locale, 'error.fatalTitle')}</h1>
          <p>{translate(this.props.locale, 'error.fatalBody')}</p>
          <button
            type="button"
            className="button button--primary"
            onClick={() => this.setState({ crashed: false })}
          >
            {translate(this.props.locale, 'common.retry')}
          </button>
        </div>
      </main>
    );
  }
}

import { Component, type ErrorInfo, type ReactNode } from "react";
import { error as logError } from "@tauri-apps/plugin-log";

interface Props {
  /** Bereich fürs App-Log, z. B. „Detailansicht“ */
  area: string;
  /** Ersatzanzeige; `retry` versucht es erneut. */
  fallback: (retry: () => void) => ReactNode;
  /** Ändert sich der Wert (z. B. andere Version gewählt), wird automatisch neu versucht. */
  resetKey?: unknown;
  children: ReactNode;
}

interface State {
  failed: boolean;
}

/**
 * Fängt Abstürze beim Rendern ab, damit nur der betroffene Bereich ausfällt
 * und nicht das ganze Fenster leer wird. Der Fehler landet im App-Log.
 */
export class ErrorBoundary extends Component<Props, State> {
  state: State = { failed: false };

  static getDerivedStateFromError(): State {
    return { failed: true };
  }

  componentDidCatch(error: unknown, info: ErrorInfo) {
    const detail = error instanceof Error ? (error.stack ?? error.message) : String(error);
    logError(`Oberfläche abgestürzt (${this.props.area}): ${detail}\n${info.componentStack ?? ""}`).catch(() => {});
  }

  componentDidUpdate(prev: Props) {
    if (this.state.failed && !Object.is(prev.resetKey, this.props.resetKey)) this.retry();
  }

  retry = () => this.setState({ failed: false });

  render() {
    return this.state.failed ? this.props.fallback(this.retry) : this.props.children;
  }
}

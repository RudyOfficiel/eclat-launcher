import type { ErrorInfo, ReactNode } from "react";
import { Component } from "react";
import { CircleAlert } from "lucide-react";
import { t } from "../lib/i18n";
import { Button } from "./ui/Button";
import { Card } from "./ui/Card";

interface ErrorBoundaryState {
  error: Error | null;
}

export class ErrorBoundary extends Component<
  { children: ReactNode },
  ErrorBoundaryState
> {
  state: ErrorBoundaryState = { error: null };

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo): void {
    console.error("Éclat Launcher render error", error, info.componentStack);
  }

  render() {
    if (this.state.error) {
      return (
        <div className="flex h-full items-center justify-center bg-bg p-6">
          <Card className="w-full max-w-lg p-6">
            <div className="grid h-11 w-11 place-items-center rounded-xl border border-danger/20 bg-danger/10 text-danger">
              <CircleAlert className="h-5 w-5" />
            </div>
            <h1 className="mt-4 font-display text-lg font-semibold">
              {t("L'interface a rencontré une erreur")}
            </h1>
            <p className="mt-2 text-sm leading-relaxed text-muted">
              {t(
                "Une erreur inattendue a interrompu l'affichage. Recharge l'interface pour continuer. Tes réglages et tes fichiers ne sont pas modifiés.",
              )}
            </p>
            <details className="mt-4 rounded-lg border border-line bg-bg/50 p-3">
              <summary className="cursor-pointer text-[11.5px] font-medium text-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60">
                {t("Détails techniques")}
              </summary>
              <pre className="mt-2 max-h-40 overflow-auto whitespace-pre-wrap break-words text-[11px] leading-relaxed text-subtle">
                {this.state.error.message}
                {this.state.error.stack ? `\n\n${this.state.error.stack}` : ""}
              </pre>
            </details>
            <Button className="mt-5" onClick={() => window.location.reload()}>
              {t("Recharger l'interface")}
            </Button>
          </Card>
        </div>
      );
    }

    return this.props.children;
  }
}

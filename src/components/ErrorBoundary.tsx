import React from "react";
import { AlertTriangle, RotateCcw } from "lucide-react";

interface ErrorBoundaryState {
  hasError: boolean;
  message: string;
}

export class ErrorBoundary extends React.Component<
  { children: React.ReactNode },
  ErrorBoundaryState
> {
  state: ErrorBoundaryState = { hasError: false, message: "" };

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return {
      hasError: true,
      message: error.message || "An unexpected UI error occurred.",
    };
  }

  componentDidCatch(error: Error): void {
    console.error("[Luti'O Media ErrorBoundary]", error);
  }

  private handleReset = (): void => {
    this.setState({ hasError: false, message: "" });
  };

  render(): React.ReactNode {
    if (this.state.hasError) {
      return (
        <div className="flex min-h-[280px] flex-col items-center justify-center gap-4 rounded-xl border border-lutio-border bg-lutio-surface p-8 text-center">
          <AlertTriangle className="h-8 w-8 text-lutio-rose" />
          <div className="space-y-1">
            <h2 className="text-lg font-semibold text-lutio-text">Something went wrong</h2>
            <p className="max-w-md text-sm text-lutio-muted">{this.state.message}</p>
          </div>
          <button type="button" onClick={this.handleReset} className="lutio-btn-primary">
            <RotateCcw className="h-4 w-4" />
            Reload view
          </button>
        </div>
      );
    }
    return this.props.children;
  }
}

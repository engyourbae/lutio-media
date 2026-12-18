import { useEffect, useState } from "react";
import { Download, X } from "lucide-react";
import { isTauriRuntime } from "../lib/platform";

interface BeforeInstallPromptEvent extends Event {
  prompt: () => Promise<void>;
  userChoice: Promise<{ outcome: "accepted" | "dismissed" }>;
}

export function InstallPrompt() {
  const [deferred, setDeferred] = useState<BeforeInstallPromptEvent | null>(null);
  const [dismissed, setDismissed] = useState(false);

  useEffect(() => {
    if (isTauriRuntime()) return;
    const handler = (event: Event) => {
      event.preventDefault();
      setDeferred(event as BeforeInstallPromptEvent);
    };
    window.addEventListener("beforeinstallprompt", handler);
    return () => window.removeEventListener("beforeinstallprompt", handler);
  }, []);

  if (!deferred || dismissed) return null;

  const handleInstall = async () => {
    await deferred.prompt();
    await deferred.userChoice;
    setDeferred(null);
  };

  return (
    <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-lutio-rose/40 bg-lutio-burgundy/25 px-4 py-3 text-sm">
      <div className="flex items-center gap-2.5 text-lutio-text">
        <Download className="h-4 w-4 text-lutio-rose" />
        <span>Install Luti&apos;O Media as an app for faster offline shell launch.</span>
      </div>
      <div className="flex items-center gap-2">
        <button type="button" onClick={() => void handleInstall()} className="lutio-btn-primary py-1.5 text-xs">
          Install App
        </button>
        <button
          type="button"
          onClick={() => setDismissed(true)}
          aria-label="Dismiss install banner"
          className="rounded-lg p-1.5 text-lutio-muted hover:bg-lutio-surfaceAlt hover:text-lutio-text"
        >
          <X className="h-4 w-4" />
        </button>
      </div>
    </div>
  );
}

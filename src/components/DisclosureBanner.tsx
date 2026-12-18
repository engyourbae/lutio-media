import { ShieldCheck } from "lucide-react";
import { t } from "../lib/i18n";
import { usePreferences } from "../state/preferencesState";

export function DisclosureBanner({ compact = false }: { compact?: boolean }) {
  const { preferences, disclosure } = usePreferences();
  if (!preferences.privacy.show_cookie_disclosure && compact) return null;

  return (
    <div className="flex items-start gap-3 rounded-xl border border-lutio-border bg-lutio-surface/80 p-3.5 text-xs text-lutio-muted">
      <ShieldCheck className="mt-0.5 h-4 w-4 shrink-0 text-lutio-rose" />
      <div className="space-y-0.5">
        <p className="font-medium text-lutio-text">{t(preferences.language, "disclosureTitle")}</p>
        <p className="leading-relaxed">{disclosure.summary}</p>
      </div>
    </div>
  );
}

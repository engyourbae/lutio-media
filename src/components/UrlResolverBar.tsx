import React, { useState } from "react";
import { Link2, Loader2 } from "lucide-react";
import { t } from "../lib/i18n";
import { lutioApi } from "../lib/platform";
import { useAppState } from "../state/appState";
import { useLibrary } from "../state/libraryState";
import { usePlayback } from "../state/playbackState";
import { usePreferences } from "../state/preferencesState";

export function UrlResolverBar() {
  const { preferences } = usePreferences();
  const { openMedia } = usePlayback();
  const { refreshAll } = useLibrary();
  const { notify } = useAppState();
  const [urlInput, setUrlInput] = useState("");
  const [busy, setBusy] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const raw = urlInput.trim();
    if (!raw) return;
    setBusy(true);
    try {
      const item = await lutioApi.resolveMediaUrl(raw, preferences.privacy.youtube_nocookie_mode);
      await openMedia(item);
      await refreshAll();
      setUrlInput("");
      notify(`Loaded ${item.title}`, "success");
    } catch (err) {
      notify(err instanceof Error ? err.message : "Could not resolve media URL.", "error");
    } finally {
      setBusy(false);
    }
  };

  return (
    <form onSubmit={(e) => void handleSubmit(e)} className="flex flex-col gap-2 sm:flex-row">
      <div className="relative flex-1">
        <Link2 className="pointer-events-none absolute left-3.5 top-1/2 h-4 w-4 -translate-y-1/2 text-lutio-muted" />
        <input
          type="url"
          value={urlInput}
          onChange={(e) => setUrlInput(e.target.value)}
          placeholder={t(preferences.language, "resolvePlaceholder")}
          className="lutio-input pl-10"
          aria-label="Official media URL"
        />
      </div>
      <button type="submit" disabled={busy || !urlInput.trim()} className="lutio-btn-primary shrink-0">
        {busy && <Loader2 className="h-4 w-4 animate-spin" />}
        {t(preferences.language, "resolveBtn")}
      </button>
    </form>
  );
}

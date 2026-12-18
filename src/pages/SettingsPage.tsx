import { useState } from "react";
import { Download, KeyRound, RefreshCw, Shield, Trash2, Upload } from "lucide-react";
import { DisclosureBanner } from "../components/DisclosureBanner";
import { ProviderStatusBadge } from "../components/ProviderStatusBadge";
import { t } from "../lib/i18n";
import { lutioApi } from "../lib/platform";
import { useAppState } from "../state/appState";
import { useLibrary } from "../state/libraryState";
import { usePreferences } from "../state/preferencesState";
import { useProviders } from "../state/providerState";
import type { AccentPreset, Language, ProviderId, StartupPage } from "../types/domain";

const ACCENTS: Array<{ id: AccentPreset; label: string; swatch: string }> = [
  { id: "burgundy", label: "Signature Burgundy", swatch: "#592334" },
  { id: "velvet_rose", label: "Velvet Rose", swatch: "#732f48" },
  { id: "deep_plum", label: "Deep Plum", swatch: "#42213d" },
  { id: "obsidian_slate", label: "Obsidian Slate", swatch: "#2e3440" },
];

export function SettingsPage() {
  const { preferences, updatePreferences, exportSettingsJson, importSettingsJson } = usePreferences();
  const { providers, healthMap, checkingHealth, runHealthCheck, configureCredential } = useProviders();
  const { clearHistory } = useLibrary();
  const { runtime, appVersion, notify } = useAppState();

  const [credInputs, setCredInputs] = useState<Partial<Record<ProviderId, string>>>({});
  const [importText, setImportText] = useState("");
  const [showImport, setShowImport] = useState(false);

  const patchPrefs = async (partial: Partial<typeof preferences>) => {
    try {
      await updatePreferences({ ...preferences, ...partial });
    } catch (err) {
      notify(err instanceof Error ? err.message : "Failed saving preferences.", "error");
    }
  };

  const handleSaveCredential = async (providerId: ProviderId) => {
    const val = credInputs[providerId] ?? "";
    try {
      await configureCredential(providerId, val);
      setCredInputs((prev) => ({ ...prev, [providerId]: "" }));
      notify(
        val.trim()
          ? `Credential stored in encrypted session vault for ${providerId}.`
          : `Cleared session credential for ${providerId}.`,
        "success"
      );
    } catch (err) {
      notify(err instanceof Error ? err.message : "Could not update credential.", "error");
    }
  };

  const handleExport = async () => {
    const json = await exportSettingsJson();
    const blob = new Blob([json], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "lutio-media-settings.json";
    a.click();
    URL.revokeObjectURL(url);
    notify("Settings exported.", "success");
  };

  const handleImport = async () => {
    try {
      await importSettingsJson(importText);
      setImportText("");
      setShowImport(false);
      notify("Settings imported successfully.", "success");
    } catch (err) {
      notify(err instanceof Error ? err.message : "Invalid settings JSON.", "error");
    }
  };

  const handleClearCache = async () => {
    const removed = await lutioApi.clearCache();
    notify(`Cache cleared (${removed} database entries removed).`, "info");
  };

  return (
    <div className="space-y-6 pb-8">
      <header className="space-y-1">
        <h1 className="text-xl font-bold text-lutio-text">{t(preferences.language, "navSettings")}</h1>
        <p className="text-sm text-lutio-muted">
          Luti&apos;O Media v{appVersion} · Runtime:{" "}
          <strong className="text-lutio-text">
            {runtime === "tauri-desktop" ? "Tauri 2 Desktop" : "Web / PWA"}
          </strong>
        </p>
      </header>

      {/* Appearance & Language */}
      <section className="lutio-card space-y-5 p-5">
        <h2 className="text-base font-semibold text-lutio-text">Appearance &amp; Behavior</h2>

        <div className="grid gap-4 sm:grid-cols-2">
          <label className="space-y-1.5 text-sm">
            <span className="text-lutio-muted">Theme</span>
            <select
              value={preferences.theme}
              onChange={(e) => void patchPrefs({ theme: e.target.value })}
              className="lutio-input"
            >
              <option value="dark">Deep Dark (#101014)</option>
              <option value="midnight">Midnight (#0B0B0E)</option>
            </select>
          </label>

          <label className="space-y-1.5 text-sm">
            <span className="text-lutio-muted">Language</span>
            <select
              value={preferences.language}
              onChange={(e) => void patchPrefs({ language: e.target.value as Language })}
              className="lutio-input"
            >
              <option value="en">English</option>
              <option value="id">Bahasa Indonesia</option>
            </select>
          </label>

          <label className="space-y-1.5 text-sm">
            <span className="text-lutio-muted">Startup page</span>
            <select
              value={preferences.startup_page}
              onChange={(e) => void patchPrefs({ startup_page: e.target.value as StartupPage })}
              className="lutio-input"
            >
              <option value="home">Home</option>
              <option value="discover">Discover</option>
              <option value="search">Search</option>
              <option value="library">My Library</option>
              <option value="last_visited">Last Visited</option>
            </select>
          </label>

          <label className="space-y-1.5 text-sm">
            <span className="text-lutio-muted">
              Max cache entries ({preferences.max_cache_entries})
            </span>
            <input
              type="range"
              min={20}
              max={500}
              step={20}
              value={preferences.max_cache_entries}
              onChange={(e) => void patchPrefs({ max_cache_entries: Number(e.target.value) })}
              className="w-full accent-[#B66B82]"
            />
          </label>
        </div>

        <div className="space-y-2">
          <span className="text-sm text-lutio-muted">Accent color</span>
          <div className="flex flex-wrap gap-2">
            {ACCENTS.map((item) => (
              <button
                key={item.id}
                type="button"
                onClick={() => void patchPrefs({ accent: item.id })}
                className={`flex items-center gap-2 rounded-lg border px-3 py-2 text-xs font-medium ${
                  preferences.accent === item.id
                    ? "border-lutio-rose bg-lutio-burgundy/30 text-lutio-text"
                    : "border-lutio-border text-lutio-muted"
                }`}
              >
                <span className="h-3.5 w-3.5 rounded-full" style={{ backgroundColor: item.swatch }} />
                {item.label}
              </button>
            ))}
          </div>
        </div>

        <div className="grid gap-3 sm:grid-cols-2">
          <label className="flex items-center gap-2.5 text-sm text-lutio-text">
            <input
              type="checkbox"
              checked={preferences.reduced_motion}
              onChange={(e) => void patchPrefs({ reduced_motion: e.target.checked })}
              className="h-4 w-4 accent-[#B66B82]"
            />
            Reduced animations
          </label>
          <label className="flex items-center gap-2.5 text-sm text-lutio-text">
            <input
              type="checkbox"
              checked={preferences.update_notifications}
              onChange={(e) => void patchPrefs({ update_notifications: e.target.checked })}
              className="h-4 w-4 accent-[#B66B82]"
            />
            Update notifications
          </label>
        </div>
      </section>

      {/* Provider Management */}
      <section className="lutio-card space-y-4 p-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="flex items-center gap-2 text-base font-semibold text-lutio-text">
            <KeyRound className="h-4 w-4 text-lutio-rose" />
            Provider Management
          </h2>
          <button
            type="button"
            disabled={checkingHealth}
            onClick={() => void runHealthCheck()}
            className="lutio-btn-ghost text-xs"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${checkingHealth ? "animate-spin" : ""}`} />
            {t(preferences.language, "runHealthCheck")}
          </button>
        </div>

        <div className="space-y-3">
          {providers.map((p) => {
            const health = healthMap[p.provider_id];
            return (
              <div
                key={p.provider_id}
                className="space-y-2.5 rounded-xl border border-lutio-border bg-[#141419] p-4"
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <span className="font-semibold text-lutio-text">{p.display_name}</span>
                  <ProviderStatusBadge status={p.connection_status} />
                </div>
                <p className="text-xs text-lutio-muted">{p.setup_hint}</p>
                {health && <p className="text-xs text-lutio-rose">{health.message}</p>}
                {runtime === "tauri-desktop" && (
                  <div className="flex flex-col gap-2 sm:flex-row">
                    <input
                      type="password"
                      value={credInputs[p.provider_id] ?? ""}
                      onChange={(e) =>
                        setCredInputs((prev) => ({ ...prev, [p.provider_id]: e.target.value }))
                      }
                      placeholder={
                        p.provider_id === "youtube"
                          ? "Session YouTube Data API v3 key..."
                          : `Session ${p.display_name} OAuth access token...`
                      }
                      className="lutio-input text-xs"
                      autoComplete="off"
                    />
                    <button
                      type="button"
                      onClick={() => void handleSaveCredential(p.provider_id)}
                      className="lutio-btn-ghost shrink-0 text-xs"
                    >
                      Save / Clear
                    </button>
                  </div>
                )}
              </div>
            );
          })}
        </div>
      </section>

      {/* Privacy & Data */}
      <section className="lutio-card space-y-4 p-5">
        <h2 className="flex items-center gap-2 text-base font-semibold text-lutio-text">
          <Shield className="h-4 w-4 text-lutio-rose" />
          Privacy &amp; Data Controls
        </h2>

        <div className="grid gap-3 sm:grid-cols-2">
          <label className="flex items-center gap-2.5 text-sm text-lutio-text">
            <input
              type="checkbox"
              checked={preferences.privacy.youtube_nocookie_mode}
              onChange={(e) =>
                void patchPrefs({
                  privacy: { ...preferences.privacy, youtube_nocookie_mode: e.target.checked },
                })
              }
              className="h-4 w-4 accent-[#B66B82]"
            />
            YouTube privacy-enhanced embeds (nocookie)
          </label>
          <label className="flex items-center gap-2.5 text-sm text-lutio-text">
            <input
              type="checkbox"
              checked={preferences.privacy.confirm_external_navigation}
              onChange={(e) =>
                void patchPrefs({
                  privacy: {
                    ...preferences.privacy,
                    confirm_external_navigation: e.target.checked,
                  },
                })
              }
              className="h-4 w-4 accent-[#B66B82]"
            />
            Confirm before opening external links
          </label>
          <label className="flex items-center gap-2.5 text-sm text-lutio-text">
            <input
              type="checkbox"
              checked={preferences.privacy.persist_search_history}
              onChange={(e) =>
                void patchPrefs({
                  privacy: { ...preferences.privacy, persist_search_history: e.target.checked },
                })
              }
              className="h-4 w-4 accent-[#B66B82]"
            />
            Save local search history
          </label>
          <label className="flex items-center gap-2.5 text-sm text-lutio-text">
            <input
              type="checkbox"
              checked={preferences.privacy.persist_activity_history}
              onChange={(e) =>
                void patchPrefs({
                  privacy: { ...preferences.privacy, persist_activity_history: e.target.checked },
                })
              }
              className="h-4 w-4 accent-[#B66B82]"
            />
            Save local playback activity
          </label>
        </div>

        <DisclosureBanner />

        <div className="flex flex-wrap gap-2 pt-2">
          <button type="button" onClick={() => void handleExport()} className="lutio-btn-ghost text-xs">
            <Download className="h-3.5 w-3.5" />
            {t(preferences.language, "exportSettings")}
          </button>
          <button
            type="button"
            onClick={() => setShowImport(!showImport)}
            className="lutio-btn-ghost text-xs"
          >
            <Upload className="h-3.5 w-3.5" />
            {t(preferences.language, "importSettings")}
          </button>
          <button type="button" onClick={() => void handleClearCache()} className="lutio-btn-ghost text-xs">
            <Trash2 className="h-3.5 w-3.5" />
            {t(preferences.language, "clearCache")}
          </button>
          <button
            type="button"
            onClick={() => {
              void clearHistory();
              notify("History cleared.", "info");
            }}
            className="lutio-btn-ghost text-xs hover:text-rose-300"
          >
            <Trash2 className="h-3.5 w-3.5" />
            {t(preferences.language, "clearHistory")}
          </button>
        </div>

        {showImport && (
          <div className="space-y-2 border-t border-lutio-border pt-3">
            <textarea
              value={importText}
              onChange={(e) => setImportText(e.target.value)}
              rows={5}
              placeholder="Paste exported lutio-media-settings.json content..."
              className="lutio-input font-mono text-xs"
            />
            <button
              type="button"
              onClick={() => void handleImport()}
              disabled={!importText.trim()}
              className="lutio-btn-primary text-xs"
            >
              Apply imported settings
            </button>
          </div>
        )}
      </section>
    </div>
  );
}

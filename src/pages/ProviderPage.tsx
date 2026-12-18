import { ExternalLink, RefreshCw } from "lucide-react";
import { MediaCard } from "../components/MediaCard";
import { ProviderStatusBadge } from "../components/ProviderStatusBadge";
import { UrlResolverBar } from "../components/UrlResolverBar";
import { providerDisplayName, providerHomeUrl } from "../lib/urlResolver";
import { useAppState } from "../state/appState";
import { useLibrary } from "../state/libraryState";
import { usePreferences } from "../state/preferencesState";
import { useProviders } from "../state/providerState";
import { fromSavedItem, type ProviderId } from "../types/domain";

export function ProviderPage({ providerId }: { providerId: ProviderId }) {
  const { providers, healthMap, checkingHealth, runHealthCheck } = useProviders();
  const { favorites } = useLibrary();
  const { confirmExternal } = useAppState();
  const { preferences } = usePreferences();

  const descriptor = providers.find((p) => p.provider_id === providerId);
  const health = healthMap[providerId];
  const savedForProvider = favorites.filter((f) => f.provider === providerId);
  const name = providerDisplayName(providerId);

  return (
    <div className="space-y-6">
      <header className="lutio-card space-y-4 p-5">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="space-y-1.5">
            <div className="flex flex-wrap items-center gap-2.5">
              <h1 className="text-2xl font-bold text-lutio-text">{name}</h1>
              {descriptor && <ProviderStatusBadge status={descriptor.connection_status} />}
            </div>
            <p className="max-w-2xl text-sm text-lutio-muted">
              {descriptor?.setup_hint ?? `Official ${name} integration hub.`}
            </p>
          </div>
          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              disabled={checkingHealth}
              onClick={() => void runHealthCheck()}
              className="lutio-btn-ghost text-xs"
            >
              <RefreshCw className={`h-3.5 w-3.5 ${checkingHealth ? "animate-spin" : ""}`} />
              Check Health
            </button>
            <button
              type="button"
              onClick={() =>
                void confirmExternal(
                  providerHomeUrl(providerId),
                  preferences.privacy.confirm_external_navigation
                )
              }
              className="lutio-btn-primary text-xs"
            >
              <ExternalLink className="h-3.5 w-3.5" />
              Open {name}
            </button>
          </div>
        </div>

        {descriptor && (
          <div className="flex flex-wrap gap-1.5">
            {descriptor.capabilities.map((cap) => (
              <span
                key={cap}
                className="rounded-md border border-lutio-border bg-[#141419] px-2 py-0.5 text-[11px] text-lutio-muted"
              >
                {cap.replace(/_/g, " ")}
              </span>
            ))}
          </div>
        )}

        {health && (
          <p className="rounded-lg bg-[#141419] px-3 py-2 text-xs text-lutio-muted">
            Health check: {health.message}
            {health.latency_ms !== null ? ` (${health.latency_ms}ms)` : ""}
          </p>
        )}

        <p className="text-xs text-lutio-muted">{descriptor?.ad_policy_note}</p>
      </header>

      <section className="lutio-card space-y-3 p-4">
        <h2 className="text-sm font-semibold text-lutio-text">Embed an official {name} link</h2>
        <UrlResolverBar />
      </section>

      <section className="space-y-3">
        <h2 className="text-base font-semibold text-lutio-text">
          Saved {name} Items ({savedForProvider.length})
        </h2>
        {savedForProvider.length === 0 ? (
          <p className="lutio-card p-6 text-center text-sm text-lutio-muted">
            No saved {name} items yet. Paste an official {name} HTTPS link above or search to add items.
          </p>
        ) : (
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
            {savedForProvider.map((item) => (
              <MediaCard key={`${item.provider}:${item.id}`} item={fromSavedItem(item)} />
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

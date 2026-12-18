import type React from "react";
import { ArrowRight, Compass, Disc3, Music2, PlaySquare, Search } from "lucide-react";
import { DisclosureBanner } from "../components/DisclosureBanner";
import { InstallPrompt } from "../components/InstallPrompt";
import { MediaCard } from "../components/MediaCard";
import { ProviderStatusBadge } from "../components/ProviderStatusBadge";
import { UrlResolverBar } from "../components/UrlResolverBar";
import { t } from "../lib/i18n";
import { useAppState } from "../state/appState";
import { useLibrary } from "../state/libraryState";
import { usePreferences } from "../state/preferencesState";
import { useProviders } from "../state/providerState";
import { fromSavedItem, type NavTab, type ProviderId } from "../types/domain";

const SERVICE_META: Record<
  ProviderId,
  { icon: React.ComponentType<{ className?: string }>; desc: string; tab: NavTab }
> = {
  youtube: {
    icon: PlaySquare,
    desc: "Official YouTube IFrame Player, oEmbed resolution & optional Data API v3 search.",
    tab: "youtube",
  },
  spotify: {
    icon: Music2,
    desc: "Official Spotify Embeds & oEmbed metadata respecting account eligibility.",
    tab: "spotify",
  },
  soundcloud: {
    icon: Disc3,
    desc: "Official SoundCloud Widget Player preserving creator attribution & branding.",
    tab: "soundcloud",
  },
};

export function HomePage() {
  const { setActiveTab } = useAppState();
  const { preferences } = usePreferences();
  const { providers } = useProviders();
  const { recentItems, collections, favorites } = useLibrary();

  return (
    <div className="space-y-8">
      <InstallPrompt />

      <section className="relative overflow-hidden rounded-2xl border border-lutio-border bg-gradient-to-br from-lutio-burgundy/45 via-lutio-surface to-lutio-bg p-6 sm:p-8">
        <div className="max-w-2xl space-y-4">
          <p className="inline-flex items-center rounded-full border border-lutio-rose/30 bg-lutio-burgundy/30 px-3 py-1 text-xs font-medium text-lutio-text">
            Luti&apos;O Media · {t(preferences.language, "tagline")}
          </p>
          <h1 className="text-2xl font-bold tracking-tight text-lutio-text sm:text-3xl">
            One lightweight hub for official media platforms
          </h1>
          <p className="text-sm leading-relaxed text-lutio-muted">
            Paste any official YouTube, Spotify, or SoundCloud link to open it in its native
            embed player, organize your personal library locally, or run unified authorized searches.
          </p>
          <UrlResolverBar />
          <div className="flex flex-wrap gap-2 pt-1">
            <button type="button" onClick={() => setActiveTab("search")} className="lutio-btn-primary text-xs">
              <Search className="h-3.5 w-3.5" />
              Universal Search
            </button>
            <button type="button" onClick={() => setActiveTab("discover")} className="lutio-btn-ghost text-xs">
              <Compass className="h-3.5 w-3.5" />
              Explore Official Hubs
            </button>
          </div>
        </div>
      </section>

      <section className="space-y-3">
        <div className="flex items-center justify-between">
          <h2 className="text-base font-semibold text-lutio-text">Service Availability</h2>
          <button
            type="button"
            onClick={() => setActiveTab("settings")}
            className="text-xs font-medium text-lutio-rose hover:underline"
          >
            Manage providers
          </button>
        </div>
        <div className="grid gap-4 md:grid-cols-3">
          {providers.map((provider) => {
            const meta = SERVICE_META[provider.provider_id];
            const Icon = meta.icon;
            return (
              <button
                key={provider.provider_id}
                type="button"
                onClick={() => setActiveTab(meta.tab)}
                className="lutio-card flex flex-col gap-3 p-4 text-left"
              >
                <div className="flex items-center justify-between">
                  <div className="flex items-center gap-2.5">
                    <span className="flex h-9 w-9 items-center justify-center rounded-lg bg-lutio-burgundy/40 text-lutio-rose">
                      <Icon className="h-5 w-5" />
                    </span>
                    <span className="text-sm font-semibold text-lutio-text">
                      {provider.display_name}
                    </span>
                  </div>
                  <ProviderStatusBadge status={provider.connection_status} />
                </div>
                <p className="text-xs leading-relaxed text-lutio-muted">{meta.desc}</p>
                <span className="mt-auto inline-flex items-center gap-1 text-xs font-medium text-lutio-rose">
                  Open workspace <ArrowRight className="h-3.5 w-3.5" />
                </span>
              </button>
            );
          })}
        </div>
      </section>

      {recentItems.length > 0 && (
        <section className="space-y-3">
          <div className="flex items-center justify-between">
            <h2 className="text-base font-semibold text-lutio-text">Recent Activity</h2>
            <button
              type="button"
              onClick={() => setActiveTab("history")}
              className="text-xs font-medium text-lutio-rose hover:underline"
            >
              View all history
            </button>
          </div>
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
            {recentItems.slice(0, 4).map((entry) => (
              <MediaCard key={entry.entry_id} item={fromSavedItem(entry.item)} />
            ))}
          </div>
        </section>
      )}

      <section className="grid gap-4 md:grid-cols-2">
        <div className="lutio-card space-y-3 p-4">
          <div className="flex items-center justify-between">
            <h2 className="text-base font-semibold text-lutio-text">Saved Collections</h2>
            <button
              type="button"
              onClick={() => setActiveTab("library")}
              className="text-xs font-medium text-lutio-rose hover:underline"
            >
              Open library
            </button>
          </div>
          {collections.length === 0 ? (
            <p className="text-xs text-lutio-muted">
              No collections created yet. Group saved videos, playlists, and tracks in My Library.
            </p>
          ) : (
            <ul className="space-y-2">
              {collections.slice(0, 4).map((col) => (
                <li
                  key={col.id}
                  className="flex items-center justify-between rounded-lg bg-[#141419] px-3 py-2 text-sm"
                >
                  <span className="truncate font-medium text-lutio-text">{col.name}</span>
                  <span className="text-xs text-lutio-muted">{col.item_count} items</span>
                </li>
              ))}
            </ul>
          )}
        </div>

        <div className="lutio-card space-y-3 p-4">
          <h2 className="text-base font-semibold text-lutio-text">Local Workspace Summary</h2>
          <div className="grid grid-cols-3 gap-3 text-center">
            <div className="rounded-lg bg-[#141419] p-3">
              <p className="text-xl font-bold text-lutio-text">{favorites.length}</p>
              <p className="text-[11px] text-lutio-muted">Saved Items</p>
            </div>
            <div className="rounded-lg bg-[#141419] p-3">
              <p className="text-xl font-bold text-lutio-text">{collections.length}</p>
              <p className="text-[11px] text-lutio-muted">Collections</p>
            </div>
            <div className="rounded-lg bg-[#141419] p-3">
              <p className="text-xl font-bold text-lutio-text">{recentItems.length}</p>
              <p className="text-[11px] text-lutio-muted">Recent Items</p>
            </div>
          </div>
          <p className="text-xs text-lutio-muted">
            All saved library metadata and preferences remain stored locally on your device.
          </p>
        </div>
      </section>

      <DisclosureBanner compact />
    </div>
  );
}

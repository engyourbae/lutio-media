import { invoke } from "@tauri-apps/api/core";
import {
  ALL_PROVIDERS,
  DEFAULT_DISCLOSURE,
  DEFAULT_PREFERENCES,
  toSavedItem,
  type AppPreferences,
  type BootstrapInfo,
  type Collection,
  type EmbedSpec,
  type HistoryEntry,
  type MediaItem,
  type ProviderDescriptor,
  type ProviderHealth,
  type ProviderId,
  type SavedItem,
  type SearchHistoryEntry,
  type SearchQuery,
  type SettingsExport,
  type UnifiedSearchResponse,
} from "../types/domain";
import { webStorage } from "./indexedDb";
import {
  buildEmbedSpecFromItem,
  externalSearchUrl,
  parseProviderUrl,
  providerDisplayName,
  providerHomeUrl,
  sanitizeSearchQuery,
  validateExternalUrl,
  validateThumbnailUrl,
} from "./urlResolver";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

const WEB_DEFAULT_PROVIDERS: ProviderDescriptor[] = [
  {
    provider_id: "youtube",
    display_name: "YouTube",
    capabilities: ["o_embed_resolve", "url_embed", "playback_event_sync", "external_navigation"],
    connection_status: "available",
    official_home_url: providerHomeUrl("youtube"),
    ad_policy_note:
      "Embedded YouTube IFrame Player preserves native controls, branding, and any YouTube-served advertisements.",
    setup_hint:
      "Official embeds & URL resolution work immediately. Use Desktop mode with YOUTUBE_API_KEY for Data API v3 search.",
  },
  {
    provider_id: "spotify",
    display_name: "Spotify",
    capabilities: [
      "o_embed_resolve",
      "url_embed",
      "external_navigation",
      "policy_gated_web_playback_sdk",
    ],
    connection_status: "available",
    official_home_url: providerHomeUrl("spotify"),
    ad_policy_note:
      "Spotify Embeds obey Spotify account eligibility. Free accounts may hear previews or Spotify-controlled ads.",
    setup_hint:
      "Spotify Embeds & URL resolution work immediately. Configure OAuth PKCE for Web API search.",
  },
  {
    provider_id: "soundcloud",
    display_name: "SoundCloud",
    capabilities: ["o_embed_resolve", "url_embed", "playback_event_sync", "external_navigation"],
    connection_status: "available",
    official_home_url: providerHomeUrl("soundcloud"),
    ad_policy_note:
      "SoundCloud Widget embeds preserve creator attribution, SoundCloud branding, and platform-controlled ads.",
    setup_hint:
      "SoundCloud Widget & URL resolution work immediately. Add an authorized OAuth token for official API search.",
  },
];

// Session-only search cache for Web/PWA mode (bounded LRU).
const webSearchCache = new Map<string, { expires: number; value: UnifiedSearchResponse }>();

async function fetchOfficialOEmbed(
  provider: ProviderId,
  canonicalUrl: string
): Promise<Partial<Pick<MediaItem, "title" | "creator" | "creator_url" | "thumbnail_url">>> {
  const endpoint =
    provider === "youtube"
      ? `https://www.youtube.com/oembed?url=${encodeURIComponent(canonicalUrl)}&format=json`
      : provider === "spotify"
        ? `https://open.spotify.com/oembed?url=${encodeURIComponent(canonicalUrl)}`
        : `https://soundcloud.com/oembed?url=${encodeURIComponent(canonicalUrl)}&format=json`;
  const ctrl = new AbortController();
  const timer = window.setTimeout(() => ctrl.abort(), 5000);
  try {
    const resp = await fetch(endpoint, { signal: ctrl.signal });
    if (!resp.ok) return {};
    const data = (await resp.json()) as {
      title?: string;
      author_name?: string;
      author_url?: string;
      thumbnail_url?: string;
      provider_name?: string;
    };
    let safeAuthorUrl: string | null = null;
    if (data.author_url) {
      try {
        safeAuthorUrl = validateExternalUrl(data.author_url).toString();
      } catch {
        safeAuthorUrl = null;
      }
    }
    return {
      title: data.title?.trim() || undefined,
      creator: data.author_name?.trim() || data.provider_name?.trim() || undefined,
      creator_url: safeAuthorUrl,
      thumbnail_url: validateThumbnailUrl(data.thumbnail_url),
    };
  } catch {
    return {};
  } finally {
    window.clearTimeout(timer);
  }
}

export const lutioApi = {
  async getBootstrapInfo(): Promise<BootstrapInfo> {
    if (isTauriRuntime()) {
      return invoke<BootstrapInfo>("get_bootstrap_info");
    }
    const prefs = await webStorage.loadPreferences().catch(() => DEFAULT_PREFERENCES);
    return {
      app_version: "0.1.0",
      runtime: "web-pwa",
      preferences: prefs,
      providers: WEB_DEFAULT_PROVIDERS,
      recovery: { recovered: false, backup_path: null, reason: null },
      disclosure: DEFAULT_DISCLOSURE,
    };
  },

  async listProviders(): Promise<ProviderDescriptor[]> {
    if (isTauriRuntime()) return invoke<ProviderDescriptor[]>("list_providers");
    return WEB_DEFAULT_PROVIDERS;
  },

  async checkProvidersHealth(): Promise<ProviderHealth[]> {
    if (isTauriRuntime()) return invoke<ProviderHealth[]>("check_providers_health");
    const now = Date.now();
    return ALL_PROVIDERS.map((p) => ({
      provider: p,
      status: navigator.onLine ? "available" : "temporarily_unavailable",
      checked_at_ms: now,
      latency_ms: null,
      message: navigator.onLine
        ? `${providerDisplayName(p)} embeds ready in PWA mode (API search requires Desktop backend or authorized OAuth token).`
        : "Browser reports offline state.",
    }));
  },

  async configureProviderCredential(
    provider: ProviderId,
    secretValue: string
  ): Promise<ProviderDescriptor> {
    if (isTauriRuntime()) {
      return invoke<ProviderDescriptor>("configure_provider_credential", {
        provider,
        secretValue,
      });
    }
    throw new Error(
      "API credentials are only stored inside the Desktop encrypted session vault. Use the desktop build for API key search."
    );
  },

  async unifiedSearch(query: SearchQuery): Promise<UnifiedSearchResponse> {
    if (isTauriRuntime()) {
      return invoke<UnifiedSearchResponse>("unified_search", { query });
    }
    const normalized = sanitizeSearchQuery(query.query);
    if (!normalized) {
      return { normalized_query: "", groups: [], total_items: 0, cache_hit: false };
    }
    const providers = query.providers.length > 0 ? query.providers : [...ALL_PROVIDERS];
    const cacheKey = `${normalized.toLowerCase()}|${providers.join(",")}`;
    const hit = webSearchCache.get(cacheKey);
    if (hit && hit.expires > Date.now()) {
      return { ...hit.value, cache_hit: true };
    }
    await webStorage.recordSearch(normalized, providers);

    // Web/PWA cannot bypass CORS or embed private API secrets; honestly report NotConfigured
    // with direct official external search fallback links.
    const groups = providers.map((p) => ({
      provider: p,
      display_name: providerDisplayName(p),
      items: [],
      next_page_token: null,
      total_results: null,
      external_search_url: externalSearchUrl(p, normalized),
      error: {
        code: "not_configured",
        message: `${providerDisplayName(p)} API search requires authorized credentials (available in Tauri desktop vault). Open official ${providerDisplayName(p)} search directly or paste a URL to embed.`,
      },
      from_cache: false,
      latency_ms: 0,
    }));

    return {
      normalized_query: normalized,
      groups,
      total_items: 0,
      cache_hit: false,
    };
  },

  async getSearchSuggestions(prefix: string): Promise<string[]> {
    if (isTauriRuntime()) {
      return invoke<string[]>("get_search_suggestions", { prefix });
    }
    const hist = await webStorage.listSearchHistory(30);
    const needle = sanitizeSearchQuery(prefix).toLowerCase();
    return hist
      .map((h) => h.query)
      .filter((q) => !needle || q.toLowerCase().includes(needle))
      .slice(0, 8);
  },

  async resolveMediaUrl(rawUrl: string, youtubePrivacyMode: boolean): Promise<MediaItem> {
    if (isTauriRuntime()) {
      return invoke<MediaItem>("resolve_media_url", { rawUrl });
    }
    const resolved = parseProviderUrl(rawUrl, youtubePrivacyMode);
    const oembed = await fetchOfficialOEmbed(resolved.provider, resolved.canonical_url);
    return {
      id: resolved.content_id,
      provider: resolved.provider,
      content_type: resolved.content_type,
      title: oembed.title ?? `${providerDisplayName(resolved.provider)} ${resolved.content_type}`,
      creator: oembed.creator ?? providerDisplayName(resolved.provider),
      creator_url: oembed.creator_url ?? null,
      thumbnail_url: oembed.thumbnail_url ?? null,
      external_url: resolved.canonical_url,
      embed_url: resolved.embed_url,
      attribution: `${providerDisplayName(resolved.provider)} · Official Embed / oEmbed`,
      published_at: null,
      duration_ms: null,
    };
  },

  async createMediaEmbed(item: MediaItem, youtubePrivacyMode: boolean): Promise<EmbedSpec> {
    if (isTauriRuntime()) {
      return invoke<EmbedSpec>("create_media_embed", { item });
    }
    const spec = buildEmbedSpecFromItem(item, youtubePrivacyMode);
    const prefs = await webStorage.loadPreferences().catch(() => DEFAULT_PREFERENCES);
    if (prefs.privacy.persist_activity_history) {
      await webStorage.recordRecent(toSavedItem(item));
    }
    return spec;
  },

  async openExternalUrl(rawUrl: string): Promise<string> {
    const validated = validateExternalUrl(rawUrl).toString();
    if (isTauriRuntime()) {
      return invoke<string>("open_external_url", { rawUrl: validated });
    }
    window.open(validated, "_blank", "noopener,noreferrer");
    return validated;
  },

  async listFavorites(provider?: ProviderId): Promise<SavedItem[]> {
    if (isTauriRuntime()) return invoke<SavedItem[]>("list_favorites", { provider: provider ?? null });
    return webStorage.listFavorites(provider);
  },

  async saveFavorite(item: MediaItem): Promise<SavedItem> {
    if (isTauriRuntime()) return invoke<SavedItem>("save_favorite", { item });
    return webStorage.saveFavorite(toSavedItem(item));
  },

  async removeFavorite(provider: ProviderId, id: string): Promise<boolean> {
    if (isTauriRuntime()) return invoke<boolean>("remove_favorite", { provider, id });
    return webStorage.removeFavorite(provider, id);
  },

  async listCollections(): Promise<Collection[]> {
    if (isTauriRuntime()) return invoke<Collection[]>("list_collections");
    return webStorage.listCollections();
  },

  async createCollection(id: string, name: string, description: string | null): Promise<Collection> {
    if (isTauriRuntime()) return invoke<Collection>("create_collection", { id, name, description });
    return webStorage.createCollection(id, name, description);
  },

  async addToCollection(collectionId: string, item: MediaItem): Promise<void> {
    if (isTauriRuntime()) {
      await invoke<void>("add_to_collection", { collectionId, item });
      return;
    }
    await webStorage.addToCollection(collectionId, toSavedItem(item));
  },

  async listCollectionItems(collectionId: string): Promise<SavedItem[]> {
    if (isTauriRuntime()) return invoke<SavedItem[]>("list_collection_items", { collectionId });
    return webStorage.listCollectionItems(collectionId);
  },

  async deleteCollection(collectionId: string): Promise<boolean> {
    if (isTauriRuntime()) return invoke<boolean>("delete_collection", { collectionId });
    return webStorage.deleteCollection(collectionId);
  },

  async listRecentItems(limit = 50): Promise<HistoryEntry[]> {
    if (isTauriRuntime()) return invoke<HistoryEntry[]>("list_recent_items", { limit });
    return webStorage.listRecent(limit);
  },

  async listSearchHistory(limit = 50): Promise<SearchHistoryEntry[]> {
    if (isTauriRuntime()) return invoke<SearchHistoryEntry[]>("list_search_history", { limit });
    return webStorage.listSearchHistory(limit);
  },

  async clearHistory(): Promise<void> {
    if (isTauriRuntime()) {
      await invoke<void>("clear_history");
      return;
    }
    await webStorage.clearHistory();
  },

  async clearCache(): Promise<number> {
    webSearchCache.clear();
    if (isTauriRuntime()) return invoke<number>("clear_cache");
    if (navigator.serviceWorker?.controller) {
      navigator.serviceWorker.controller.postMessage({ type: "LUTIO_CLEAR_CACHE" });
    }
    return 0;
  },

  async updatePreferences(preferences: AppPreferences): Promise<AppPreferences> {
    if (isTauriRuntime()) return invoke<AppPreferences>("update_preferences", { preferences });
    return webStorage.savePreferences(preferences);
  },

  async exportSettings(): Promise<SettingsExport> {
    if (isTauriRuntime()) return invoke<SettingsExport>("export_settings");
    return webStorage.exportSettings();
  },

  async importSettings(rawJson: string): Promise<AppPreferences> {
    if (isTauriRuntime()) return invoke<AppPreferences>("import_settings", { rawJson });
    return webStorage.importSettings(rawJson);
  },
};

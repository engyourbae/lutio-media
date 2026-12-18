export type ProviderId = "youtube" | "spotify" | "soundcloud";

export type ProviderCapability =
  | "authorized_search"
  | "o_embed_resolve"
  | "url_embed"
  | "details_fetch"
  | "playback_event_sync"
  | "external_navigation"
  | "policy_gated_web_playback_sdk";

export type ConnectionStatus =
  | "available"
  | "not_configured"
  | "connected"
  | "auth_expired"
  | "temporarily_unavailable"
  | "unsupported";

export type ContentType =
  | "video"
  | "track"
  | "album"
  | "playlist"
  | "podcast"
  | "episode"
  | "channel"
  | "artist"
  | "link";

export type AccentPreset = "burgundy" | "velvet_rose" | "deep_plum" | "obsidian_slate";
export type Language = "en" | "id";
export type StartupPage = "home" | "discover" | "search" | "library" | "last_visited";

export type NavTab =
  | "home"
  | "discover"
  | "search"
  | "youtube"
  | "spotify"
  | "soundcloud"
  | "library"
  | "history"
  | "settings";

export interface StructuredError {
  code: string;
  message: string;
}

export interface MediaItem {
  id: string;
  provider: ProviderId;
  content_type: ContentType;
  title: string;
  creator: string;
  creator_url: string | null;
  thumbnail_url: string | null;
  external_url: string;
  embed_url: string | null;
  attribution: string;
  published_at: string | null;
  duration_ms: number | null;
}

export interface SavedItem {
  id: string;
  provider: ProviderId;
  content_type: ContentType;
  title: string;
  creator: string;
  creator_url: string | null;
  thumbnail_url: string | null;
  external_url: string;
  embed_url: string | null;
  attribution: string;
  saved_at_ms: number;
}

export interface Collection {
  id: string;
  name: string;
  description: string | null;
  item_count: number;
  created_at_ms: number;
  updated_at_ms: number;
}

export interface HistoryEntry {
  entry_id: string;
  item: SavedItem;
  opened_at_ms: number;
}

export interface SearchHistoryEntry {
  id: number;
  query: string;
  providers_csv: string;
  searched_at_ms: number;
}

export interface EmbedSpec {
  provider: ProviderId;
  embed_url: string;
  allow_attributes: string;
  title: string;
  aspect_ratio: string;
  min_height_px: number;
  attribution: string;
  supports_event_sync: boolean;
  external_url: string;
  notice: string | null;
}

export interface ProviderDescriptor {
  provider_id: ProviderId;
  display_name: string;
  capabilities: ProviderCapability[];
  connection_status: ConnectionStatus;
  official_home_url: string;
  ad_policy_note: string;
  setup_hint: string;
}

export interface ProviderHealth {
  provider: ProviderId;
  status: ConnectionStatus;
  checked_at_ms: number;
  latency_ms: number | null;
  message: string;
}

export interface SearchQuery {
  query: string;
  providers: ProviderId[];
  limit_per_provider: number;
  page_token: string | null;
}

export interface ProviderSearchGroup {
  provider: ProviderId;
  display_name: string;
  items: MediaItem[];
  next_page_token: string | null;
  total_results: number | null;
  external_search_url: string;
  error: StructuredError | null;
  from_cache: boolean;
  latency_ms: number;
}

export interface UnifiedSearchResponse {
  normalized_query: string;
  groups: ProviderSearchGroup[];
  total_items: number;
  cache_hit: boolean;
}

export interface PrivacySettings {
  youtube_nocookie_mode: boolean;
  confirm_external_navigation: boolean;
  persist_search_history: boolean;
  persist_activity_history: boolean;
  show_cookie_disclosure: boolean;
}

export interface AppPreferences {
  theme: string;
  accent: AccentPreset;
  language: Language;
  startup_page: StartupPage;
  max_cache_entries: number;
  default_search_providers: ProviderId[];
  reduced_motion: boolean;
  update_notifications: boolean;
  privacy: PrivacySettings;
}

export interface ProviderConfigRecord {
  provider: ProviderId;
  enabled: boolean;
  public_client_id: string | null;
  privacy_mode: boolean;
  updated_at_ms: number;
}

export interface SettingsExport {
  schema_version: number;
  exported_at_ms: number;
  preferences: AppPreferences;
  provider_configs: ProviderConfigRecord[];
}

export interface AdPrivacyDisclosure {
  lutio_injects_ads: boolean;
  third_party_ads_preserved: boolean;
  summary: string;
}

export interface RecoveryInfo {
  recovered: boolean;
  backup_path: string | null;
  reason: string | null;
}

export interface BootstrapInfo {
  app_version: string;
  runtime: "tauri-desktop" | "web-pwa";
  preferences: AppPreferences;
  providers: ProviderDescriptor[];
  recovery: RecoveryInfo;
  disclosure: AdPrivacyDisclosure;
}

export const ALL_PROVIDERS: readonly ProviderId[] = ["youtube", "spotify", "soundcloud"] as const;

export const DEFAULT_PREFERENCES: AppPreferences = {
  theme: "dark",
  accent: "burgundy",
  language: "en",
  startup_page: "home",
  max_cache_entries: 120,
  default_search_providers: ["youtube", "spotify", "soundcloud"],
  reduced_motion: false,
  update_notifications: true,
  privacy: {
    youtube_nocookie_mode: true,
    confirm_external_navigation: false,
    persist_search_history: true,
    persist_activity_history: true,
    show_cookie_disclosure: true,
  },
};

export const DEFAULT_DISCLOSURE: AdPrivacyDisclosure = {
  lutio_injects_ads: false,
  third_party_ads_preserved: true,
  summary:
    "Luti'O Media inserts zero advertisements of its own. Embedded players from YouTube, Spotify, and SoundCloud operate under each platform's own terms and may display provider-controlled ads, cookies, or account restrictions.",
};

export function toSavedItem(item: MediaItem, savedAt = Date.now()): SavedItem {
  return {
    id: item.id,
    provider: item.provider,
    content_type: item.content_type,
    title: item.title,
    creator: item.creator,
    creator_url: item.creator_url,
    thumbnail_url: item.thumbnail_url,
    external_url: item.external_url,
    embed_url: item.embed_url,
    attribution: item.attribution,
    saved_at_ms: savedAt,
  };
}

export function fromSavedItem(saved: SavedItem): MediaItem {
  return {
    id: saved.id,
    provider: saved.provider,
    content_type: saved.content_type,
    title: saved.title,
    creator: saved.creator,
    creator_url: saved.creator_url,
    thumbnail_url: saved.thumbnail_url,
    external_url: saved.external_url,
    embed_url: saved.embed_url,
    attribution: saved.attribution,
    published_at: null,
    duration_ms: null,
  };
}

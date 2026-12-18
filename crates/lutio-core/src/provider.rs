use crate::error::LutioResult;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Official third-party media providers supported by Luti'O Media.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderId {
    YouTube,
    Spotify,
    SoundCloud,
}

impl ProviderId {
    pub const ALL: [ProviderId; 3] = [
        ProviderId::YouTube,
        ProviderId::Spotify,
        ProviderId::SoundCloud,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            ProviderId::YouTube => "youtube",
            ProviderId::Spotify => "spotify",
            ProviderId::SoundCloud => "soundcloud",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            ProviderId::YouTube => "YouTube",
            ProviderId::Spotify => "Spotify",
            ProviderId::SoundCloud => "SoundCloud",
        }
    }

    pub fn official_home_url(&self) -> &'static str {
        match self {
            ProviderId::YouTube => "https://www.youtube.com/",
            ProviderId::Spotify => "https://open.spotify.com/",
            ProviderId::SoundCloud => "https://soundcloud.com/",
        }
    }

    pub fn external_search_url(&self, query: &str) -> String {
        let encoded =
            url::form_urlencoded::byte_serialize(query.trim().as_bytes()).collect::<String>();
        match self {
            ProviderId::YouTube => {
                format!("https://www.youtube.com/results?search_query={encoded}")
            }
            ProviderId::Spotify => format!("https://open.spotify.com/search/{encoded}"),
            ProviderId::SoundCloud => format!("https://soundcloud.com/search?q={encoded}"),
        }
    }
}

impl fmt::Display for ProviderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ProviderId {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "youtube" | "yt" => Ok(ProviderId::YouTube),
            "spotify" | "sp" => Ok(ProviderId::Spotify),
            "soundcloud" | "sc" => Ok(ProviderId::SoundCloud),
            other => Err(format!("Unknown provider id: {other}")),
        }
    }
}

/// Capabilities explicitly advertised by a provider adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderCapability {
    AuthorizedSearch,
    OEmbedResolve,
    UrlEmbed,
    DetailsFetch,
    PlaybackEventSync,
    ExternalNavigation,
    PolicyGatedWebPlaybackSdk,
}

/// Honest runtime status displayed in Settings and Provider cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionStatus {
    Available,
    NotConfigured,
    Connected,
    AuthExpired,
    TemporarilyUnavailable,
    Unsupported,
}

impl ConnectionStatus {
    pub fn label(&self) -> &'static str {
        match self {
            ConnectionStatus::Available => "Available",
            ConnectionStatus::NotConfigured => "Not configured",
            ConnectionStatus::Connected => "Connected",
            ConnectionStatus::AuthExpired => "Authentication expired",
            ConnectionStatus::TemporarilyUnavailable => "Temporarily unavailable",
            ConnectionStatus::Unsupported => "Unsupported",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentType {
    Video,
    Track,
    Album,
    Playlist,
    Podcast,
    Episode,
    Channel,
    Artist,
    Link,
}

impl fmt::Display for ContentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            ContentType::Video => "video",
            ContentType::Track => "track",
            ContentType::Album => "album",
            ContentType::Playlist => "playlist",
            ContentType::Podcast => "podcast",
            ContentType::Episode => "episode",
            ContentType::Channel => "channel",
            ContentType::Artist => "artist",
            ContentType::Link => "link",
        };
        f.write_str(label)
    }
}

/// Normalized media card metadata sourced exclusively from official APIs/oEmbed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaItem {
    pub id: String,
    pub provider: ProviderId,
    pub content_type: ContentType,
    pub title: String,
    pub creator: String,
    pub creator_url: Option<String>,
    pub thumbnail_url: Option<String>,
    pub external_url: String,
    pub embed_url: Option<String>,
    pub attribution: String,
    pub published_at: Option<String>,
    pub duration_ms: Option<u64>,
}

/// Extended details fetched via official provider APIs when available.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaDetails {
    pub item: MediaItem,
    pub description: Option<String>,
    pub extra_attribution: Option<String>,
    pub embed_supported: bool,
    pub sdk_playback_policy_note: Option<String>,
}

/// Safe descriptor for mounting a native provider player iframe (no raw untrusted HTML).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbedSpec {
    pub provider: ProviderId,
    pub embed_url: String,
    pub allow_attributes: String,
    pub title: String,
    pub aspect_ratio: String,
    pub min_height_px: u32,
    pub attribution: String,
    pub supports_event_sync: bool,
    pub external_url: String,
    pub notice: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub providers: Vec<ProviderId>,
    pub limit_per_provider: u32,
    pub page_token: Option<String>,
}

impl SearchQuery {
    pub fn normalized_limit(&self) -> u32 {
        self.limit_per_provider.clamp(1, 25)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchPage {
    pub provider: ProviderId,
    pub items: Vec<MediaItem>,
    pub next_page_token: Option<String>,
    pub total_results: Option<u64>,
    pub external_search_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderHealth {
    pub provider: ProviderId,
    pub status: ConnectionStatus,
    pub checked_at_ms: i64,
    pub latency_ms: Option<u64>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderDescriptor {
    pub provider_id: ProviderId,
    pub display_name: String,
    pub capabilities: Vec<ProviderCapability>,
    pub connection_status: ConnectionStatus,
    pub official_home_url: String,
    pub ad_policy_note: String,
    pub setup_hint: String,
}

/// Shared contract implemented by every independent provider adapter.
/// Unsupported operations must return `LutioError::UnsupportedCapability` instead of fake data.
#[async_trait]
pub trait MediaProvider: Send + Sync {
    fn provider_id(&self) -> ProviderId;
    fn display_name(&self) -> &'static str;
    fn capabilities(&self) -> Vec<ProviderCapability>;
    fn connection_status(&self) -> ConnectionStatus;
    fn descriptor(&self) -> ProviderDescriptor;

    async fn search(&self, query: &SearchQuery) -> LutioResult<SearchPage>;
    async fn resolve(&self, raw_url: &str) -> LutioResult<MediaItem>;
    async fn get_details(&self, item_id: &str) -> LutioResult<MediaDetails>;
    fn create_embed(&self, item: &MediaItem, privacy_mode: bool) -> LutioResult<EmbedSpec>;
    fn open_external(&self, target_url: &str) -> LutioResult<String>;
    async fn health_check(&self) -> ProviderHealth;
}

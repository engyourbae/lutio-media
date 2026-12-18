use crate::http::{build_production_client, current_time_ms, map_http_status, map_reqwest_error};
use async_trait::async_trait;
use lutio_core::{
    ConnectionStatus, ContentType, EmbedSpec, LutioError, LutioResult, MediaDetails, MediaItem,
    MediaProvider, ProviderCapability, ProviderDescriptor, ProviderHealth, ProviderId, SearchPage,
    SearchQuery,
};
use lutio_security::{parse_provider_url, validate_thumbnail_url};
use reqwest::Client;
use serde::Deserialize;
use std::time::Instant;

const SPOTIFY_API_BASE: &str = "https://api.spotify.com/v1";
const SPOTIFY_OEMBED: &str = "https://open.spotify.com/oembed";

#[derive(Debug, Clone)]
pub struct SpotifyProvider {
    client: Client,
    access_token: Option<String>,
    api_base: String,
    oembed_url: String,
}

#[derive(Debug, Deserialize)]
struct SpotifyOEmbed {
    title: Option<String>,
    thumbnail_url: Option<String>,
    provider_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SpotifySearchResponse {
    tracks: Option<SpotifyTrackList>,
    albums: Option<SpotifyAlbumList>,
    playlists: Option<SpotifyPlaylistList>,
}

#[derive(Debug, Deserialize)]
struct SpotifyTrackList {
    #[serde(default)]
    items: Vec<SpotifyTrack>,
    total: Option<u64>,
    next: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SpotifyAlbumList {
    #[serde(default)]
    items: Vec<SpotifyAlbum>,
}

#[derive(Debug, Deserialize)]
struct SpotifyPlaylistList {
    #[serde(default)]
    items: Vec<Option<SpotifyPlaylist>>,
}

#[derive(Debug, Deserialize)]
struct SpotifyArtist {
    name: String,
}

#[derive(Debug, Deserialize)]
struct SpotifyImage {
    url: String,
}

#[derive(Debug, Deserialize)]
struct SpotifyAlbum {
    id: String,
    name: String,
    #[serde(default)]
    artists: Vec<SpotifyArtist>,
    #[serde(default)]
    images: Vec<SpotifyImage>,
    release_date: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SpotifyTrack {
    id: String,
    name: String,
    duration_ms: Option<u64>,
    #[serde(default)]
    artists: Vec<SpotifyArtist>,
    album: Option<SpotifyAlbum>,
}

#[derive(Debug, Deserialize)]
struct SpotifyPlaylist {
    id: String,
    name: String,
    owner: Option<SpotifyOwner>,
    #[serde(default)]
    images: Vec<SpotifyImage>,
}

#[derive(Debug, Deserialize)]
struct SpotifyOwner {
    display_name: Option<String>,
}

impl SpotifyProvider {
    pub fn new(access_token: Option<String>) -> LutioResult<Self> {
        let token = access_token.and_then(|t| {
            let trimmed = t.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        });
        Ok(Self {
            client: build_production_client()?,
            access_token: token,
            api_base: SPOTIFY_API_BASE.to_string(),
            oembed_url: SPOTIFY_OEMBED.to_string(),
        })
    }

    #[cfg(any(test, feature = "test-support"))]
    pub fn new_for_testing(
        access_token: Option<String>,
        api_base: String,
        oembed_url: String,
    ) -> LutioResult<Self> {
        Ok(Self {
            client: crate::http::build_test_client()?,
            access_token,
            api_base,
            oembed_url,
        })
    }

    fn embed_kind(ct: ContentType) -> Option<&'static str> {
        match ct {
            ContentType::Track => Some("track"),
            ContentType::Album => Some("album"),
            ContentType::Playlist => Some("playlist"),
            ContentType::Podcast => Some("show"),
            ContentType::Episode => Some("episode"),
            ContentType::Artist => Some("artist"),
            _ => None,
        }
    }
}

#[async_trait]
impl MediaProvider for SpotifyProvider {
    fn provider_id(&self) -> ProviderId {
        ProviderId::Spotify
    }

    fn display_name(&self) -> &'static str {
        "Spotify"
    }

    fn capabilities(&self) -> Vec<ProviderCapability> {
        let mut caps = vec![
            ProviderCapability::OEmbedResolve,
            ProviderCapability::UrlEmbed,
            ProviderCapability::ExternalNavigation,
            ProviderCapability::PolicyGatedWebPlaybackSdk,
        ];
        if self.access_token.is_some() {
            caps.push(ProviderCapability::AuthorizedSearch);
            caps.push(ProviderCapability::DetailsFetch);
        }
        caps
    }

    fn connection_status(&self) -> ConnectionStatus {
        if self.access_token.is_some() {
            ConnectionStatus::Connected
        } else {
            ConnectionStatus::Available
        }
    }

    fn descriptor(&self) -> ProviderDescriptor {
        ProviderDescriptor {
            provider_id: ProviderId::Spotify,
            display_name: "Spotify".to_string(),
            capabilities: self.capabilities(),
            connection_status: self.connection_status(),
            official_home_url: ProviderId::Spotify.official_home_url().to_string(),
            ad_policy_note: "Spotify Embeds obey Spotify account eligibility. Free accounts may hear previews or Spotify-controlled ads. Web Playback SDK is policy-gated and not guaranteed for all accounts.".to_string(),
            setup_hint: "Spotify Embed & oEmbed work immediately. Authorize via OAuth PKCE (SPOTIFY_CLIENT_ID) for Web API search.".to_string(),
        }
    }

    async fn search(&self, query: &SearchQuery) -> LutioResult<SearchPage> {
        let token = self.access_token.as_deref().ok_or_else(|| {
            LutioError::NotConfigured(
                "Spotify Web API OAuth token required for API search; use external Spotify search fallback".to_string(),
            )
        })?;
        let q = query.query.trim();
        if q.is_empty() {
            return Err(LutioError::InvalidInput(
                "Search query cannot be empty".to_string(),
            ));
        }

        let offset = query
            .page_token
            .as_deref()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        let limit = query.normalized_limit();

        let resp = self
            .client
            .get(format!("{}/search", self.api_base))
            .bearer_auth(token)
            .query(&[
                ("q", q),
                ("type", "track,album,playlist"),
                ("limit", &limit.to_string()),
                ("offset", &offset.to_string()),
            ])
            .send()
            .await
            .map_err(|e| map_reqwest_error("spotify", e))?;
        let status = resp.status();
        if !status.is_success() {
            let retry_after = resp
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok());
            return Err(map_http_status("spotify", status, retry_after));
        }

        let parsed: SpotifySearchResponse = resp
            .json()
            .await
            .map_err(|e| LutioError::Serialization(format!("Spotify search decode error: {e}")))?;

        let mut items = Vec::new();
        let mut total_results = None;
        let mut next_page_token = None;

        if let Some(tracks) = parsed.tracks {
            total_results = tracks.total;
            if tracks.next.is_some() {
                next_page_token = Some((offset + limit).to_string());
            }
            for tr in tracks.items {
                let artists = tr
                    .artists
                    .iter()
                    .map(|a| a.name.as_str())
                    .collect::<Vec<&str>>()
                    .join(", ");
                let thumb = tr
                    .album
                    .as_ref()
                    .and_then(|al| al.images.first())
                    .and_then(|im| validate_thumbnail_url(&im.url));
                items.push(MediaItem {
                    id: tr.id.clone(),
                    provider: ProviderId::Spotify,
                    content_type: ContentType::Track,
                    title: tr.name,
                    creator: if artists.is_empty() {
                        "Spotify Artist".to_string()
                    } else {
                        artists
                    },
                    creator_url: None,
                    thumbnail_url: thumb,
                    external_url: format!("https://open.spotify.com/track/{}", tr.id),
                    embed_url: Some(format!("https://open.spotify.com/embed/track/{}", tr.id)),
                    attribution: "Spotify · Official Web API".to_string(),
                    published_at: tr.album.and_then(|a| a.release_date),
                    duration_ms: tr.duration_ms,
                });
            }
        }

        if let Some(albums) = parsed.albums {
            for al in albums.items {
                let artists = al
                    .artists
                    .iter()
                    .map(|a| a.name.as_str())
                    .collect::<Vec<&str>>()
                    .join(", ");
                let thumb = al
                    .images
                    .first()
                    .and_then(|im| validate_thumbnail_url(&im.url));
                items.push(MediaItem {
                    id: al.id.clone(),
                    provider: ProviderId::Spotify,
                    content_type: ContentType::Album,
                    title: al.name,
                    creator: if artists.is_empty() {
                        "Spotify Artist".to_string()
                    } else {
                        artists
                    },
                    creator_url: None,
                    thumbnail_url: thumb,
                    external_url: format!("https://open.spotify.com/album/{}", al.id),
                    embed_url: Some(format!("https://open.spotify.com/embed/album/{}", al.id)),
                    attribution: "Spotify · Official Web API".to_string(),
                    published_at: al.release_date,
                    duration_ms: None,
                });
            }
        }

        if let Some(playlists) = parsed.playlists {
            for pl in playlists.items.into_iter().flatten() {
                let thumb = pl
                    .images
                    .first()
                    .and_then(|im| validate_thumbnail_url(&im.url));
                items.push(MediaItem {
                    id: pl.id.clone(),
                    provider: ProviderId::Spotify,
                    content_type: ContentType::Playlist,
                    title: pl.name,
                    creator: pl
                        .owner
                        .and_then(|o| o.display_name)
                        .unwrap_or_else(|| "Spotify".to_string()),
                    creator_url: None,
                    thumbnail_url: thumb,
                    external_url: format!("https://open.spotify.com/playlist/{}", pl.id),
                    embed_url: Some(format!("https://open.spotify.com/embed/playlist/{}", pl.id)),
                    attribution: "Spotify · Official Web API".to_string(),
                    published_at: None,
                    duration_ms: None,
                });
            }
        }

        Ok(SearchPage {
            provider: ProviderId::Spotify,
            items,
            next_page_token,
            total_results,
            external_search_url: ProviderId::Spotify.external_search_url(q),
        })
    }

    async fn resolve(&self, raw_url: &str) -> LutioResult<MediaItem> {
        let resolved = parse_provider_url(raw_url, true)?;
        if resolved.provider != ProviderId::Spotify {
            return Err(LutioError::UnsupportedUrl(
                "URL does not belong to Spotify".to_string(),
            ));
        }

        let mut title = format!(
            "Spotify {} ({})",
            resolved.content_type, resolved.content_id
        );
        let mut thumbnail_url = None;
        let mut creator = "Spotify".to_string();

        if let Ok(resp) = self
            .client
            .get(&self.oembed_url)
            .query(&[("url", resolved.canonical_url.as_str())])
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(oe) = resp.json::<SpotifyOEmbed>().await {
                    if let Some(t) = oe.title.filter(|s| !s.trim().is_empty()) {
                        title = t;
                    }
                    if let Some(p) = oe.provider_name.filter(|s| !s.trim().is_empty()) {
                        creator = p;
                    }
                    thumbnail_url = oe.thumbnail_url.as_deref().and_then(validate_thumbnail_url);
                }
            }
        }

        Ok(MediaItem {
            id: resolved.content_id,
            provider: ProviderId::Spotify,
            content_type: resolved.content_type,
            title,
            creator,
            creator_url: None,
            thumbnail_url,
            external_url: resolved.canonical_url,
            embed_url: resolved.embed_url,
            attribution: "Spotify · Official Embed / oEmbed".to_string(),
            published_at: None,
            duration_ms: None,
        })
    }

    async fn get_details(&self, item_id: &str) -> LutioResult<MediaDetails> {
        let token = self.access_token.as_deref().ok_or_else(|| {
            LutioError::NotConfigured("Spotify OAuth access token required".to_string())
        })?;

        let resp = self
            .client
            .get(format!("{}/tracks/{item_id}", self.api_base))
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| map_reqwest_error("spotify", e))?;
        if !resp.status().is_success() {
            return Err(map_http_status("spotify", resp.status(), None));
        }
        let tr: SpotifyTrack = resp
            .json()
            .await
            .map_err(|e| LutioError::Serialization(format!("Spotify track decode error: {e}")))?;
        let artists = tr
            .artists
            .iter()
            .map(|a| a.name.as_str())
            .collect::<Vec<&str>>()
            .join(", ");
        let thumb = tr
            .album
            .as_ref()
            .and_then(|al| al.images.first())
            .and_then(|im| validate_thumbnail_url(&im.url));

        Ok(MediaDetails {
            item: MediaItem {
                id: tr.id.clone(),
                provider: ProviderId::Spotify,
                content_type: ContentType::Track,
                title: tr.name,
                creator: if artists.is_empty() { "Spotify Artist".to_string() } else { artists },
                creator_url: None,
                thumbnail_url: thumb,
                external_url: format!("https://open.spotify.com/track/{}", tr.id),
                embed_url: Some(format!("https://open.spotify.com/embed/track/{}", tr.id)),
                attribution: "Spotify · Official Web API".to_string(),
                published_at: tr.album.and_then(|a| a.release_date),
                duration_ms: tr.duration_ms,
            },
            description: None,
            extra_attribution: Some("Metadata returned by Spotify Web API.".to_string()),
            embed_supported: true,
            sdk_playback_policy_note: Some(
                "Full in-browser streaming via Spotify Web Playback SDK requires eligible Spotify Premium account and current developer policy approval.".to_string(),
            ),
        })
    }

    fn create_embed(&self, item: &MediaItem, _privacy_mode: bool) -> LutioResult<EmbedSpec> {
        let kind = Self::embed_kind(item.content_type).ok_or_else(|| {
            LutioError::UnsupportedCapability {
                provider: "spotify".to_string(),
                capability: format!("embed_{}", item.content_type),
            }
        })?;
        let height = match item.content_type {
            ContentType::Track | ContentType::Episode => 152,
            _ => 352,
        };
        Ok(EmbedSpec {
            provider: ProviderId::Spotify,
            embed_url: format!("https://open.spotify.com/embed/{kind}/{}?utm_source=lutio_media", item.id),
            allow_attributes: "autoplay; clipboard-write; encrypted-media; fullscreen; picture-in-picture".to_string(),
            title: format!("Spotify Embed — {}", item.title),
            aspect_ratio: "16 / 9".to_string(),
            min_height_px: height,
            attribution: "Spotify · Official Embed Player".to_string(),
            supports_event_sync: false,
            external_url: item.external_url.clone(),
            notice: Some("Playback availability depends on your Spotify login session and account eligibility.".to_string()),
        })
    }

    fn open_external(&self, target_url: &str) -> LutioResult<String> {
        let (provider, parsed) = lutio_security::validate_provider_url(target_url)?;
        if provider != ProviderId::Spotify {
            return Err(LutioError::UnsupportedUrl(
                "Expected a Spotify URL".to_string(),
            ));
        }
        Ok(parsed.to_string())
    }

    async fn health_check(&self) -> ProviderHealth {
        let start = Instant::now();
        let probe = self
            .client
            .get(&self.oembed_url)
            .query(&[(
                "url",
                "https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC",
            )])
            .send()
            .await;
        let latency = start.elapsed().as_millis() as u64;
        match probe {
            Ok(resp) if resp.status().is_success() => ProviderHealth {
                provider: ProviderId::Spotify,
                status: self.connection_status(),
                checked_at_ms: current_time_ms(),
                latency_ms: Some(latency),
                message: if self.access_token.is_some() {
                    "Spotify oEmbed reachable; OAuth session token configured.".to_string()
                } else {
                    "Spotify oEmbed & Embeds available; Web API search requires OAuth PKCE."
                        .to_string()
                },
            },
            Ok(resp) => ProviderHealth {
                provider: ProviderId::Spotify,
                status: ConnectionStatus::TemporarilyUnavailable,
                checked_at_ms: current_time_ms(),
                latency_ms: Some(latency),
                message: format!("Spotify probe returned HTTP {}", resp.status().as_u16()),
            },
            Err(e) => ProviderHealth {
                provider: ProviderId::Spotify,
                status: ConnectionStatus::TemporarilyUnavailable,
                checked_at_ms: current_time_ms(),
                latency_ms: Some(latency),
                message: format!("Spotify unreachable: {e}"),
            },
        }
    }
}

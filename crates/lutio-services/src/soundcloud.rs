use crate::http::{build_production_client, current_time_ms, map_http_status, map_reqwest_error};
use async_trait::async_trait;
use lutio_core::{
    ConnectionStatus, ContentType, EmbedSpec, LutioError, LutioResult, MediaDetails, MediaItem,
    MediaProvider, ProviderCapability, ProviderDescriptor, ProviderHealth, ProviderId, SearchPage,
    SearchQuery,
};
use lutio_security::{parse_provider_url, validate_external_url, validate_thumbnail_url};
use reqwest::Client;
use serde::Deserialize;
use std::time::Instant;

const SOUNDCLOUD_API_BASE: &str = "https://api.soundcloud.com";
const SOUNDCLOUD_OEMBED: &str = "https://soundcloud.com/oembed";

#[derive(Debug, Clone)]
pub struct SoundCloudProvider {
    client: Client,
    access_token: Option<String>,
    api_base: String,
    oembed_url: String,
}

#[derive(Debug, Deserialize)]
struct ScOEmbed {
    title: Option<String>,
    author_name: Option<String>,
    author_url: Option<String>,
    thumbnail_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ScTrack {
    id: u64,
    title: String,
    permalink_url: String,
    artwork_url: Option<String>,
    duration: Option<u64>,
    created_at: Option<String>,
    description: Option<String>,
    user: Option<ScUser>,
}

#[derive(Debug, Deserialize)]
struct ScUser {
    username: String,
    permalink_url: Option<String>,
}

impl SoundCloudProvider {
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
            api_base: SOUNDCLOUD_API_BASE.to_string(),
            oembed_url: SOUNDCLOUD_OEMBED.to_string(),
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

    fn widget_url(canonical_url: &str) -> String {
        let encoded =
            url::form_urlencoded::byte_serialize(canonical_url.as_bytes()).collect::<String>();
        format!(
            "https://w.soundcloud.com/player/?url={encoded}&color=%23592334&auto_play=false&show_user=true&show_comments=true&show_artwork=true&visual=true"
        )
    }
}

#[async_trait]
impl MediaProvider for SoundCloudProvider {
    fn provider_id(&self) -> ProviderId {
        ProviderId::SoundCloud
    }

    fn display_name(&self) -> &'static str {
        "SoundCloud"
    }

    fn capabilities(&self) -> Vec<ProviderCapability> {
        let mut caps = vec![
            ProviderCapability::OEmbedResolve,
            ProviderCapability::UrlEmbed,
            ProviderCapability::PlaybackEventSync,
            ProviderCapability::ExternalNavigation,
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
            provider_id: ProviderId::SoundCloud,
            display_name: "SoundCloud".to_string(),
            capabilities: self.capabilities(),
            connection_status: self.connection_status(),
            official_home_url: ProviderId::SoundCloud.official_home_url().to_string(),
            ad_policy_note: "SoundCloud Widget embeds preserve creator attribution, SoundCloud branding, and any platform-controlled advertising or preview limits.".to_string(),
            setup_hint: "Official oEmbed & Widget embeds work immediately. Provide an authorized SoundCloud OAuth token for official API search.".to_string(),
        }
    }

    async fn search(&self, query: &SearchQuery) -> LutioResult<SearchPage> {
        let token = self.access_token.as_deref().ok_or_else(|| {
            LutioError::NotConfigured(
                "Authorized SoundCloud OAuth token required for API search; use external SoundCloud search fallback".to_string(),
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
            .get(format!("{}/tracks", self.api_base))
            .header(reqwest::header::AUTHORIZATION, format!("OAuth {token}"))
            .query(&[
                ("q", q),
                ("limit", &limit.to_string()),
                ("offset", &offset.to_string()),
            ])
            .send()
            .await
            .map_err(|e| map_reqwest_error("soundcloud", e))?;
        let status = resp.status();
        if !status.is_success() {
            let retry_after = resp
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok());
            return Err(map_http_status("soundcloud", status, retry_after));
        }

        let tracks: Vec<ScTrack> = resp.json().await.map_err(|e| {
            LutioError::Serialization(format!("SoundCloud search decode error: {e}"))
        })?;

        let count = tracks.len() as u32;
        let items = tracks
            .into_iter()
            .filter_map(|t| {
                let valid_url = validate_external_url(&t.permalink_url).ok()?.to_string();
                let creator_url = t
                    .user
                    .as_ref()
                    .and_then(|u| u.permalink_url.as_deref())
                    .and_then(|u| validate_external_url(u).ok())
                    .map(|u| u.to_string());
                Some(MediaItem {
                    id: t.id.to_string(),
                    provider: ProviderId::SoundCloud,
                    content_type: ContentType::Track,
                    title: t.title,
                    creator: t
                        .user
                        .map(|u| u.username)
                        .unwrap_or_else(|| "SoundCloud Creator".to_string()),
                    creator_url,
                    thumbnail_url: t.artwork_url.as_deref().and_then(validate_thumbnail_url),
                    embed_url: Some(Self::widget_url(&valid_url)),
                    external_url: valid_url,
                    attribution: "SoundCloud · Official API & Widget".to_string(),
                    published_at: t.created_at,
                    duration_ms: t.duration,
                })
            })
            .collect();

        let next_page_token = if count >= limit {
            Some((offset + limit).to_string())
        } else {
            None
        };

        Ok(SearchPage {
            provider: ProviderId::SoundCloud,
            items,
            next_page_token,
            total_results: None,
            external_search_url: ProviderId::SoundCloud.external_search_url(q),
        })
    }

    async fn resolve(&self, raw_url: &str) -> LutioResult<MediaItem> {
        let resolved = parse_provider_url(raw_url, true)?;
        if resolved.provider != ProviderId::SoundCloud {
            return Err(LutioError::UnsupportedUrl(
                "URL does not belong to SoundCloud".to_string(),
            ));
        }

        let mut title = format!("SoundCloud {}", resolved.content_id);
        let mut creator = "SoundCloud Creator".to_string();
        let mut creator_url = None;
        let mut thumbnail_url = None;

        if let Ok(resp) = self
            .client
            .get(&self.oembed_url)
            .query(&[("url", resolved.canonical_url.as_str()), ("format", "json")])
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(oe) = resp.json::<ScOEmbed>().await {
                    if let Some(t) = oe.title.filter(|s| !s.trim().is_empty()) {
                        title = t;
                    }
                    if let Some(a) = oe.author_name.filter(|s| !s.trim().is_empty()) {
                        creator = a;
                    }
                    creator_url = oe
                        .author_url
                        .as_deref()
                        .and_then(|u| validate_external_url(u).ok())
                        .map(|u| u.to_string());
                    thumbnail_url = oe.thumbnail_url.as_deref().and_then(validate_thumbnail_url);
                }
            }
        }

        Ok(MediaItem {
            id: resolved.content_id,
            provider: ProviderId::SoundCloud,
            content_type: resolved.content_type,
            title,
            creator,
            creator_url,
            thumbnail_url,
            external_url: resolved.canonical_url,
            embed_url: resolved.embed_url,
            attribution: "SoundCloud · Official oEmbed / Widget".to_string(),
            published_at: None,
            duration_ms: None,
        })
    }

    async fn get_details(&self, item_id: &str) -> LutioResult<MediaDetails> {
        let token = self.access_token.as_deref().ok_or_else(|| {
            LutioError::NotConfigured("Authorized SoundCloud OAuth token required".to_string())
        })?;
        let resp = self
            .client
            .get(format!("{}/tracks/{item_id}", self.api_base))
            .header(reqwest::header::AUTHORIZATION, format!("OAuth {token}"))
            .send()
            .await
            .map_err(|e| map_reqwest_error("soundcloud", e))?;
        if !resp.status().is_success() {
            return Err(map_http_status("soundcloud", resp.status(), None));
        }
        let t: ScTrack = resp.json().await.map_err(|e| {
            LutioError::Serialization(format!("SoundCloud track decode error: {e}"))
        })?;
        let valid_url = validate_external_url(&t.permalink_url)?.to_string();
        Ok(MediaDetails {
            item: MediaItem {
                id: t.id.to_string(),
                provider: ProviderId::SoundCloud,
                content_type: ContentType::Track,
                title: t.title,
                creator: t
                    .user
                    .as_ref()
                    .map(|u| u.username.clone())
                    .unwrap_or_else(|| "SoundCloud Creator".to_string()),
                creator_url: t
                    .user
                    .and_then(|u| u.permalink_url)
                    .and_then(|u| validate_external_url(&u).ok())
                    .map(|u| u.to_string()),
                thumbnail_url: t.artwork_url.as_deref().and_then(validate_thumbnail_url),
                embed_url: Some(Self::widget_url(&valid_url)),
                external_url: valid_url,
                attribution: "SoundCloud · Official API & Widget".to_string(),
                published_at: t.created_at,
                duration_ms: t.duration,
            },
            description: t.description,
            extra_attribution: Some(
                "Creator attribution preserved via SoundCloud Widget.".to_string(),
            ),
            embed_supported: true,
            sdk_playback_policy_note: None,
        })
    }

    fn create_embed(&self, item: &MediaItem, _privacy_mode: bool) -> LutioResult<EmbedSpec> {
        if item.content_type == ContentType::Artist {
            return Err(LutioError::UnsupportedCapability {
                provider: "soundcloud".to_string(),
                capability: "embed_artist".to_string(),
            });
        }
        Ok(EmbedSpec {
            provider: ProviderId::SoundCloud,
            embed_url: Self::widget_url(&item.external_url),
            allow_attributes: "autoplay".to_string(),
            title: format!("SoundCloud Widget — {}", item.title),
            aspect_ratio: "16 / 9".to_string(),
            min_height_px: if item.content_type == ContentType::Playlist {
                320
            } else {
                166
            },
            attribution: "SoundCloud · Official Widget API".to_string(),
            supports_event_sync: true,
            external_url: item.external_url.clone(),
            notice: Some(
                "SoundCloud branding and creator attribution remain visible inside the widget."
                    .to_string(),
            ),
        })
    }

    fn open_external(&self, target_url: &str) -> LutioResult<String> {
        let (provider, parsed) = lutio_security::validate_provider_url(target_url)?;
        if provider != ProviderId::SoundCloud {
            return Err(LutioError::UnsupportedUrl(
                "Expected a SoundCloud URL".to_string(),
            ));
        }
        Ok(parsed.to_string())
    }

    async fn health_check(&self) -> ProviderHealth {
        let start = Instant::now();
        let probe = self
            .client
            .get(&self.oembed_url)
            .query(&[
                ("url", "https://soundcloud.com/forss/flickermood"),
                ("format", "json"),
            ])
            .send()
            .await;
        let latency = start.elapsed().as_millis() as u64;
        match probe {
            Ok(resp) if resp.status().is_success() => ProviderHealth {
                provider: ProviderId::SoundCloud,
                status: self.connection_status(),
                checked_at_ms: current_time_ms(),
                latency_ms: Some(latency),
                message: if self.access_token.is_some() {
                    "SoundCloud oEmbed reachable; OAuth token configured.".to_string()
                } else {
                    "SoundCloud oEmbed & Widget available; API search requires OAuth token."
                        .to_string()
                },
            },
            Ok(resp) => ProviderHealth {
                provider: ProviderId::SoundCloud,
                status: ConnectionStatus::TemporarilyUnavailable,
                checked_at_ms: current_time_ms(),
                latency_ms: Some(latency),
                message: format!("SoundCloud probe returned HTTP {}", resp.status().as_u16()),
            },
            Err(e) => ProviderHealth {
                provider: ProviderId::SoundCloud,
                status: ConnectionStatus::TemporarilyUnavailable,
                checked_at_ms: current_time_ms(),
                latency_ms: Some(latency),
                message: format!("SoundCloud unreachable: {e}"),
            },
        }
    }
}

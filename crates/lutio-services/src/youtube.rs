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

const YOUTUBE_API_BASE: &str = "https://www.googleapis.com/youtube/v3";
const YOUTUBE_OEMBED: &str = "https://www.youtube.com/oembed";

#[derive(Debug, Clone)]
pub struct YouTubeProvider {
    client: Client,
    api_key: Option<String>,
    privacy_mode: bool,
    api_base: String,
    oembed_url: String,
}

#[derive(Debug, Deserialize)]
struct YtOEmbedResponse {
    title: Option<String>,
    author_name: Option<String>,
    author_url: Option<String>,
    thumbnail_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct YtSearchResponse {
    #[serde(rename = "nextPageToken")]
    next_page_token: Option<String>,
    #[serde(rename = "pageInfo")]
    page_info: Option<YtPageInfo>,
    #[serde(default)]
    items: Vec<YtSearchItem>,
}

#[derive(Debug, Deserialize)]
struct YtPageInfo {
    #[serde(rename = "totalResults")]
    total_results: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct YtSearchItem {
    id: YtItemId,
    snippet: YtSnippet,
}

#[derive(Debug, Deserialize)]
struct YtItemId {
    #[serde(rename = "videoId")]
    video_id: Option<String>,
    #[serde(rename = "playlistId")]
    playlist_id: Option<String>,
    #[serde(rename = "channelId")]
    channel_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct YtSnippet {
    title: String,
    #[serde(rename = "channelTitle")]
    channel_title: Option<String>,
    #[serde(rename = "channelId")]
    channel_id: Option<String>,
    #[serde(rename = "publishedAt")]
    published_at: Option<String>,
    description: Option<String>,
    thumbnails: Option<YtThumbnails>,
}

#[derive(Debug, Deserialize)]
struct YtThumbnails {
    high: Option<YtThumb>,
    medium: Option<YtThumb>,
    default: Option<YtThumb>,
}

#[derive(Debug, Deserialize)]
struct YtThumb {
    url: String,
}

#[derive(Debug, Deserialize)]
struct YtVideoListResponse {
    #[serde(default)]
    items: Vec<YtVideoRecord>,
}

#[derive(Debug, Deserialize)]
struct YtVideoRecord {
    id: String,
    snippet: YtSnippet,
}

impl YouTubeProvider {
    pub fn new(api_key: Option<String>, privacy_mode: bool) -> LutioResult<Self> {
        let key = api_key.and_then(|k| {
            let trimmed = k.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        });
        Ok(Self {
            client: build_production_client()?,
            api_key: key,
            privacy_mode,
            api_base: YOUTUBE_API_BASE.to_string(),
            oembed_url: YOUTUBE_OEMBED.to_string(),
        })
    }

    #[cfg(any(test, feature = "test-support"))]
    pub fn new_for_testing(
        api_key: Option<String>,
        api_base: String,
        oembed_url: String,
    ) -> LutioResult<Self> {
        Ok(Self {
            client: crate::http::build_test_client()?,
            api_key,
            privacy_mode: true,
            api_base,
            oembed_url,
        })
    }

    fn embed_url_for(&self, content_type: ContentType, id: &str) -> Option<String> {
        let host = if self.privacy_mode {
            "www.youtube-nocookie.com"
        } else {
            "www.youtube.com"
        };
        match content_type {
            ContentType::Video => Some(format!("https://{host}/embed/{id}?enablejsapi=1&rel=0")),
            ContentType::Playlist => Some(format!(
                "https://{host}/embed/videoseries?list={id}&enablejsapi=1&rel=0"
            )),
            _ => None,
        }
    }
}

#[async_trait]
impl MediaProvider for YouTubeProvider {
    fn provider_id(&self) -> ProviderId {
        ProviderId::YouTube
    }

    fn display_name(&self) -> &'static str {
        "YouTube"
    }

    fn capabilities(&self) -> Vec<ProviderCapability> {
        let mut caps = vec![
            ProviderCapability::OEmbedResolve,
            ProviderCapability::UrlEmbed,
            ProviderCapability::PlaybackEventSync,
            ProviderCapability::ExternalNavigation,
        ];
        if self.api_key.is_some() {
            caps.push(ProviderCapability::AuthorizedSearch);
            caps.push(ProviderCapability::DetailsFetch);
        }
        caps
    }

    fn connection_status(&self) -> ConnectionStatus {
        if self.api_key.is_some() {
            ConnectionStatus::Connected
        } else {
            ConnectionStatus::Available
        }
    }

    fn descriptor(&self) -> ProviderDescriptor {
        ProviderDescriptor {
            provider_id: ProviderId::YouTube,
            display_name: "YouTube".to_string(),
            capabilities: self.capabilities(),
            connection_status: self.connection_status(),
            official_home_url: ProviderId::YouTube.official_home_url().to_string(),
            ad_policy_note: "Embedded YouTube IFrame Player preserves native controls, branding, and any YouTube-served advertisements.".to_string(),
            setup_hint: "Official embeds & URL resolution work immediately. Add YOUTUBE_API_KEY in .env to enable authorized Data API v3 search.".to_string(),
        }
    }

    async fn search(&self, query: &SearchQuery) -> LutioResult<SearchPage> {
        let api_key = self.api_key.as_deref().ok_or_else(|| {
            LutioError::NotConfigured("YouTube Data API v3 key (YOUTUBE_API_KEY)".to_string())
        })?;

        let q = query.query.trim();
        if q.is_empty() {
            return Err(LutioError::InvalidInput(
                "Search query cannot be empty".to_string(),
            ));
        }

        let mut req = self
            .client
            .get(format!("{}/search", self.api_base))
            .query(&[
                ("part", "snippet"),
                ("type", "video,playlist"),
                ("maxResults", &query.normalized_limit().to_string()),
                ("q", q),
                ("key", api_key),
            ]);
        if let Some(token) = query.page_token.as_deref().filter(|t| !t.trim().is_empty()) {
            req = req.query(&[("pageToken", token)]);
        }

        let resp = req
            .send()
            .await
            .map_err(|e| map_reqwest_error("youtube", e))?;
        let status = resp.status();
        if !status.is_success() {
            let retry_after = resp
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok());
            return Err(map_http_status("youtube", status, retry_after));
        }

        let parsed: YtSearchResponse = resp
            .json()
            .await
            .map_err(|e| LutioError::Serialization(format!("YouTube search decode error: {e}")))?;

        let mut items = Vec::with_capacity(parsed.items.len());
        for entry in parsed.items {
            let (id, content_type, external_url) = if let Some(vid) = entry.id.video_id {
                (
                    vid.clone(),
                    ContentType::Video,
                    format!("https://www.youtube.com/watch?v={vid}"),
                )
            } else if let Some(pid) = entry.id.playlist_id {
                (
                    pid.clone(),
                    ContentType::Playlist,
                    format!("https://www.youtube.com/playlist?list={pid}"),
                )
            } else if let Some(cid) = entry.id.channel_id {
                (
                    cid.clone(),
                    ContentType::Channel,
                    format!("https://www.youtube.com/channel/{cid}"),
                )
            } else {
                continue;
            };

            let thumb = entry
                .snippet
                .thumbnails
                .as_ref()
                .and_then(|t| t.high.as_ref().or(t.medium.as_ref()).or(t.default.as_ref()))
                .and_then(|t| validate_thumbnail_url(&t.url));
            let creator_url = entry
                .snippet
                .channel_id
                .as_deref()
                .map(|cid| format!("https://www.youtube.com/channel/{cid}"));
            let embed_url = self.embed_url_for(content_type, &id);

            items.push(MediaItem {
                id,
                provider: ProviderId::YouTube,
                content_type,
                title: entry.snippet.title,
                creator: entry
                    .snippet
                    .channel_title
                    .unwrap_or_else(|| "YouTube Creator".to_string()),
                creator_url,
                thumbnail_url: thumb,
                external_url,
                embed_url,
                attribution: "YouTube · Official Data API v3".to_string(),
                published_at: entry.snippet.published_at,
                duration_ms: None,
            });
        }

        Ok(SearchPage {
            provider: ProviderId::YouTube,
            items,
            next_page_token: parsed.next_page_token,
            total_results: parsed.page_info.and_then(|p| p.total_results),
            external_search_url: ProviderId::YouTube.external_search_url(q),
        })
    }

    async fn resolve(&self, raw_url: &str) -> LutioResult<MediaItem> {
        let resolved = parse_provider_url(raw_url, self.privacy_mode)?;
        if resolved.provider != ProviderId::YouTube {
            return Err(LutioError::UnsupportedUrl(
                "URL does not belong to YouTube".to_string(),
            ));
        }

        let mut title = format!(
            "YouTube {} ({})",
            resolved.content_type, resolved.content_id
        );
        let mut creator = "YouTube".to_string();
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
                if let Ok(oembed) = resp.json::<YtOEmbedResponse>().await {
                    if let Some(t) = oembed.title.filter(|s| !s.trim().is_empty()) {
                        title = t;
                    }
                    if let Some(a) = oembed.author_name.filter(|s| !s.trim().is_empty()) {
                        creator = a;
                    }
                    creator_url = oembed
                        .author_url
                        .as_deref()
                        .and_then(|u| validate_external_url(u).ok())
                        .map(|u| u.to_string());
                    thumbnail_url = oembed
                        .thumbnail_url
                        .as_deref()
                        .and_then(validate_thumbnail_url);
                }
            }
        }

        Ok(MediaItem {
            id: resolved.content_id,
            provider: ProviderId::YouTube,
            content_type: resolved.content_type,
            title,
            creator,
            creator_url,
            thumbnail_url,
            external_url: resolved.canonical_url,
            embed_url: resolved.embed_url,
            attribution: "YouTube · Official oEmbed / IFrame Player".to_string(),
            published_at: None,
            duration_ms: None,
        })
    }

    async fn get_details(&self, item_id: &str) -> LutioResult<MediaDetails> {
        let api_key = self.api_key.as_deref().ok_or_else(|| {
            LutioError::NotConfigured("YOUTUBE_API_KEY required for full details fetch".to_string())
        })?;

        let resp = self
            .client
            .get(format!("{}/videos", self.api_base))
            .query(&[("part", "snippet"), ("id", item_id), ("key", api_key)])
            .send()
            .await
            .map_err(|e| map_reqwest_error("youtube", e))?;
        if !resp.status().is_success() {
            return Err(map_http_status("youtube", resp.status(), None));
        }

        let parsed: YtVideoListResponse = resp
            .json()
            .await
            .map_err(|e| LutioError::Serialization(format!("YouTube details decode error: {e}")))?;
        let record = parsed
            .items
            .into_iter()
            .next()
            .ok_or_else(|| LutioError::NotFound(format!("YouTube video {item_id}")))?;

        let thumb = record
            .snippet
            .thumbnails
            .as_ref()
            .and_then(|t| t.high.as_ref().or(t.medium.as_ref()).or(t.default.as_ref()))
            .and_then(|t| validate_thumbnail_url(&t.url));

        Ok(MediaDetails {
            item: MediaItem {
                id: record.id.clone(),
                provider: ProviderId::YouTube,
                content_type: ContentType::Video,
                title: record.snippet.title,
                creator: record
                    .snippet
                    .channel_title
                    .unwrap_or_else(|| "YouTube Creator".to_string()),
                creator_url: record
                    .snippet
                    .channel_id
                    .as_deref()
                    .map(|c| format!("https://www.youtube.com/channel/{c}")),
                thumbnail_url: thumb,
                external_url: format!("https://www.youtube.com/watch?v={}", record.id),
                embed_url: self.embed_url_for(ContentType::Video, &record.id),
                attribution: "YouTube · Official Data API v3".to_string(),
                published_at: record.snippet.published_at,
                duration_ms: None,
            },
            description: record.snippet.description,
            extra_attribution: Some("Metadata returned by YouTube Data API v3.".to_string()),
            embed_supported: true,
            sdk_playback_policy_note: None,
        })
    }

    fn create_embed(&self, item: &MediaItem, privacy_mode: bool) -> LutioResult<EmbedSpec> {
        let host = if privacy_mode {
            "www.youtube-nocookie.com"
        } else {
            "www.youtube.com"
        };
        let embed_url = match item.content_type {
            ContentType::Video => format!("https://{host}/embed/{}?enablejsapi=1&rel=0", item.id),
            ContentType::Playlist => {
                format!(
                    "https://{host}/embed/videoseries?list={}&enablejsapi=1&rel=0",
                    item.id
                )
            }
            _ => {
                return Err(LutioError::UnsupportedCapability {
                    provider: "youtube".to_string(),
                    capability: format!("embed_{}", item.content_type),
                });
            }
        };

        Ok(EmbedSpec {
            provider: ProviderId::YouTube,
            embed_url,
            allow_attributes: "accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share".to_string(),
            title: format!("YouTube Player — {}", item.title),
            aspect_ratio: "16 / 9".to_string(),
            min_height_px: 320,
            attribution: "YouTube · Official IFrame Player".to_string(),
            supports_event_sync: true,
            external_url: item.external_url.clone(),
            notice: Some("Native YouTube controls and ads remain controlled by YouTube.".to_string()),
        })
    }

    fn open_external(&self, target_url: &str) -> LutioResult<String> {
        let (provider, parsed) = lutio_security::validate_provider_url(target_url)?;
        if provider != ProviderId::YouTube {
            return Err(LutioError::UnsupportedUrl(
                "Expected a YouTube URL".to_string(),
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
                ("url", "https://www.youtube.com/watch?v=dQw4w9WgXcQ"),
                ("format", "json"),
            ])
            .send()
            .await;

        let latency = start.elapsed().as_millis() as u64;
        match probe {
            Ok(resp) if resp.status().is_success() => ProviderHealth {
                provider: ProviderId::YouTube,
                status: self.connection_status(),
                checked_at_ms: current_time_ms(),
                latency_ms: Some(latency),
                message: if self.api_key.is_some() {
                    "YouTube oEmbed reachable; Data API v3 key configured.".to_string()
                } else {
                    "YouTube oEmbed & embeds available; API search not configured.".to_string()
                },
            },
            Ok(resp) => ProviderHealth {
                provider: ProviderId::YouTube,
                status: ConnectionStatus::TemporarilyUnavailable,
                checked_at_ms: current_time_ms(),
                latency_ms: Some(latency),
                message: format!("YouTube probe returned HTTP {}", resp.status().as_u16()),
            },
            Err(e) => ProviderHealth {
                provider: ProviderId::YouTube,
                status: ConnectionStatus::TemporarilyUnavailable,
                checked_at_ms: current_time_ms(),
                latency_ms: Some(latency),
                message: format!("YouTube unreachable: {e}"),
            },
        }
    }
}

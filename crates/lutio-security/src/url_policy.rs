use lutio_core::{ContentType, LutioError, LutioResult, ProviderId};
use std::net::{IpAddr, Ipv4Addr};
use url::Url;

/// Canonical hosts strictly permitted for official provider navigation and embedding.
pub const YOUTUBE_HOSTS: &[&str] = &[
    "youtube.com",
    "www.youtube.com",
    "m.youtube.com",
    "youtu.be",
    "music.youtube.com",
    "www.youtube-nocookie.com",
];

pub const SPOTIFY_HOSTS: &[&str] = &["open.spotify.com", "spotify.com"];

pub const SOUNDCLOUD_HOSTS: &[&str] = &[
    "soundcloud.com",
    "www.soundcloud.com",
    "m.soundcloud.com",
    "w.soundcloud.com",
];

pub const IMAGE_HOSTS: &[&str] = &[
    "i.ytimg.com",
    "yt3.ggpht.com",
    "i.scdn.co",
    "mosaic.scdn.co",
    "image-cdn-ak.spotifycdn.com",
    "image-cdn-fa.spotifycdn.com",
    "i1.sndcdn.com",
    "a1.sndcdn.com",
];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ResolvedProviderUrl {
    pub provider: ProviderId,
    pub content_type: ContentType,
    pub content_id: String,
    pub canonical_url: String,
    pub embed_url: Option<String>,
}

fn is_forbidden_ipv4(v4: Ipv4Addr) -> bool {
    let octets = v4.octets();
    let is_cgnat = octets[0] == 100 && (64..=127).contains(&octets[1]);
    let is_this_network = octets[0] == 0;
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        || v4.is_multicast()
        || is_cgnat
        || is_this_network
}

fn is_forbidden_host(host: &str) -> bool {
    let lower = host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if lower == "localhost" || lower.ends_with(".localhost") || lower.ends_with(".local") {
        return true;
    }
    if let Ok(ip) = lower.parse::<IpAddr>() {
        return match ip {
            IpAddr::V4(v4) => is_forbidden_ipv4(v4),
            IpAddr::V6(v6) => {
                let segs = v6.segments();
                let is_mapped_v4 = segs[0] == 0
                    && segs[1] == 0
                    && segs[2] == 0
                    && segs[3] == 0
                    && segs[4] == 0
                    && segs[5] == 0xffff;
                if is_mapped_v4 {
                    let v4 = Ipv4Addr::new(
                        (segs[6] >> 8) as u8,
                        (segs[6] & 0xff) as u8,
                        (segs[7] >> 8) as u8,
                        (segs[7] & 0xff) as u8,
                    );
                    return is_forbidden_ipv4(v4);
                }
                let is_ula = (segs[0] & 0xfe00) == 0xfc00;
                let is_link_local = (segs[0] & 0xffc0) == 0xfe80;
                v6.is_loopback()
                    || v6.is_unspecified()
                    || v6.is_multicast()
                    || is_ula
                    || is_link_local
            }
        };
    }
    false
}

/// Validates any outbound external URL before opening it in the OS browser or exposing it in UI.
/// Enforces HTTPS, rejects credentials-in-URL, blocks loopback/private IPs and dangerous schemes.
pub fn validate_external_url(raw: &str) -> LutioResult<Url> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 2048 {
        return Err(LutioError::UnsafeUrl(
            "URL must be between 1 and 2048 characters".to_string(),
        ));
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err(LutioError::UnsafeUrl(
            "URL contains control characters".to_string(),
        ));
    }

    let parsed =
        Url::parse(trimmed).map_err(|e| LutioError::UnsafeUrl(format!("Malformed URL: {e}")))?;

    if parsed.scheme() != "https" {
        return Err(LutioError::UnsafeUrl(format!(
            "Only HTTPS URLs are permitted, got scheme '{}'",
            parsed.scheme()
        )));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(LutioError::UnsafeUrl(
            "Credentials inside URLs are forbidden".to_string(),
        ));
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| LutioError::UnsafeUrl("URL missing host".to_string()))?;

    if is_forbidden_host(host) {
        return Err(LutioError::UnsafeUrl(
            "Loopback, private IP, or local hosts are forbidden".to_string(),
        ));
    }

    Ok(parsed)
}

/// Validates an external URL AND ensures it belongs strictly to one of Luti'O's official providers.
pub fn validate_provider_url(raw: &str) -> LutioResult<(ProviderId, Url)> {
    let parsed = validate_external_url(raw)?;
    let host = parsed
        .host_str()
        .ok_or_else(|| LutioError::UnsafeUrl("URL missing host".to_string()))?
        .to_ascii_lowercase();

    let provider = if host_matches(&host, YOUTUBE_HOSTS) {
        ProviderId::YouTube
    } else if host_matches(&host, SPOTIFY_HOSTS) {
        ProviderId::Spotify
    } else if host_matches(&host, SOUNDCLOUD_HOSTS) {
        ProviderId::SoundCloud
    } else {
        return Err(LutioError::UnsupportedUrl(format!(
            "Host '{host}' is not an official YouTube, Spotify, or SoundCloud domain"
        )));
    };

    Ok((provider, parsed))
}

/// Ensures thumbnail URLs are HTTPS and originate only from official CDN hosts.
pub fn validate_thumbnail_url(raw: &str) -> Option<String> {
    let parsed = validate_external_url(raw).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    if host_matches(&host, IMAGE_HOSTS) || host.ends_with(".spotifycdn.com") {
        Some(parsed.to_string())
    } else {
        None
    }
}

fn host_matches(host: &str, allowed: &[&str]) -> bool {
    allowed.iter().any(|entry| host == *entry)
}

fn is_safe_id_segment(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id != "."
        && id != ".."
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
}

/// Parses an official YouTube, Spotify, or SoundCloud URL into structured content metadata
/// and a safe official embed URL (no scraping, no unofficial proxies).
pub fn parse_provider_url(
    raw: &str,
    youtube_privacy_mode: bool,
) -> LutioResult<ResolvedProviderUrl> {
    let (provider, parsed) = validate_provider_url(raw)?;
    match provider {
        ProviderId::YouTube => parse_youtube_url(&parsed, youtube_privacy_mode),
        ProviderId::Spotify => parse_spotify_url(&parsed),
        ProviderId::SoundCloud => parse_soundcloud_url(&parsed),
    }
}

fn parse_youtube_url(parsed: &Url, privacy_mode: bool) -> LutioResult<ResolvedProviderUrl> {
    let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
    let embed_host = if privacy_mode {
        "www.youtube-nocookie.com"
    } else {
        "www.youtube.com"
    };
    let segments: Vec<&str> = parsed
        .path_segments()
        .map(|s| s.filter(|seg| !seg.is_empty()).collect())
        .unwrap_or_default();

    if host == "youtu.be" {
        let vid = segments
            .first()
            .copied()
            .ok_or_else(|| LutioError::UnsupportedUrl("Missing YouTube video ID".to_string()))?;
        if !is_safe_id_segment(vid) {
            return Err(LutioError::InvalidInput(
                "Invalid YouTube video ID".to_string(),
            ));
        }
        return Ok(ResolvedProviderUrl {
            provider: ProviderId::YouTube,
            content_type: ContentType::Video,
            content_id: vid.to_string(),
            canonical_url: format!("https://www.youtube.com/watch?v={vid}"),
            embed_url: Some(format!(
                "https://{embed_host}/embed/{vid}?enablejsapi=1&rel=0"
            )),
        });
    }

    if let Some(vid) = parsed
        .query_pairs()
        .find(|(k, _)| k == "v")
        .map(|(_, v)| v.into_owned())
    {
        if !is_safe_id_segment(&vid) {
            return Err(LutioError::InvalidInput(
                "Invalid YouTube video ID".to_string(),
            ));
        }
        return Ok(ResolvedProviderUrl {
            provider: ProviderId::YouTube,
            content_type: ContentType::Video,
            content_id: vid.clone(),
            canonical_url: format!("https://www.youtube.com/watch?v={vid}"),
            embed_url: Some(format!(
                "https://{embed_host}/embed/{vid}?enablejsapi=1&rel=0"
            )),
        });
    }

    if segments.first() == Some(&"playlist") {
        if let Some(list_id) = parsed
            .query_pairs()
            .find(|(k, _)| k == "list")
            .map(|(_, v)| v.into_owned())
        {
            if is_safe_id_segment(&list_id) {
                return Ok(ResolvedProviderUrl {
                    provider: ProviderId::YouTube,
                    content_type: ContentType::Playlist,
                    content_id: list_id.clone(),
                    canonical_url: format!("https://www.youtube.com/playlist?list={list_id}"),
                    embed_url: Some(format!(
                        "https://{embed_host}/embed/videoseries?list={list_id}&enablejsapi=1&rel=0"
                    )),
                });
            }
        }
    }

    if let [kind, id, ..] = segments.as_slice() {
        if matches!(*kind, "shorts" | "embed" | "live") && is_safe_id_segment(id) {
            return Ok(ResolvedProviderUrl {
                provider: ProviderId::YouTube,
                content_type: ContentType::Video,
                content_id: (*id).to_string(),
                canonical_url: format!("https://www.youtube.com/watch?v={id}"),
                embed_url: Some(format!(
                    "https://{embed_host}/embed/{id}?enablejsapi=1&rel=0"
                )),
            });
        }
    }

    if let Some(handle) = segments.first().filter(|s| s.starts_with('@')) {
        return Ok(ResolvedProviderUrl {
            provider: ProviderId::YouTube,
            content_type: ContentType::Channel,
            content_id: (*handle).to_string(),
            canonical_url: format!("https://www.youtube.com/{handle}"),
            embed_url: None,
        });
    }

    Err(LutioError::UnsupportedUrl(
        "Unrecognized YouTube URL format (expected video, short, playlist, or channel)".to_string(),
    ))
}

fn parse_spotify_url(parsed: &Url) -> LutioResult<ResolvedProviderUrl> {
    let mut segments: Vec<&str> = parsed
        .path_segments()
        .map(|s| s.filter(|seg| !seg.is_empty()).collect())
        .unwrap_or_default();

    // Strip optional locale prefix such as /intl-id/track/...
    if let Some(first) = segments.first() {
        if first.starts_with("intl-") {
            segments.remove(0);
        }
    }

    if let [kind, id, ..] = segments.as_slice() {
        let content_type = match *kind {
            "track" => ContentType::Track,
            "album" => ContentType::Album,
            "playlist" => ContentType::Playlist,
            "episode" => ContentType::Episode,
            "show" => ContentType::Podcast,
            "artist" => ContentType::Artist,
            _ => {
                return Err(LutioError::UnsupportedUrl(format!(
                    "Unsupported Spotify content type '{kind}'"
                )));
            }
        };
        if !is_safe_id_segment(id) {
            return Err(LutioError::InvalidInput(
                "Invalid Spotify content ID".to_string(),
            ));
        }
        return Ok(ResolvedProviderUrl {
            provider: ProviderId::Spotify,
            content_type,
            content_id: (*id).to_string(),
            canonical_url: format!("https://open.spotify.com/{kind}/{id}"),
            embed_url: Some(format!("https://open.spotify.com/embed/{kind}/{id}")),
        });
    }

    Err(LutioError::UnsupportedUrl(
        "Unrecognized Spotify URL format (expected track, album, playlist, show, episode, or artist)"
            .to_string(),
    ))
}

fn parse_soundcloud_url(parsed: &Url) -> LutioResult<ResolvedProviderUrl> {
    let segments: Vec<&str> = parsed
        .path_segments()
        .map(|s| s.filter(|seg| !seg.is_empty()).collect())
        .unwrap_or_default();

    if segments.is_empty() {
        return Err(LutioError::UnsupportedUrl(
            "SoundCloud URL must reference a track, playlist, or artist".to_string(),
        ));
    }
    if segments.first() == Some(&"search") || segments.first() == Some(&"discover") {
        return Err(LutioError::UnsupportedUrl(
            "SoundCloud search/discover pages cannot be embedded".to_string(),
        ));
    }
    if !segments.iter().all(|seg| is_safe_id_segment(seg)) {
        return Err(LutioError::InvalidInput(
            "Invalid SoundCloud URL path segment".to_string(),
        ));
    }

    let content_type = if segments.len() >= 3 && segments[1] == "sets" {
        ContentType::Playlist
    } else if segments.len() == 1 {
        ContentType::Artist
    } else {
        ContentType::Track
    };

    let canonical = format!("https://soundcloud.com/{}", segments.join("/"));
    let encoded = url::form_urlencoded::byte_serialize(canonical.as_bytes()).collect::<String>();
    let embed_url = match content_type {
        ContentType::Artist => None,
        _ => Some(format!(
            "https://w.soundcloud.com/player/?url={encoded}&color=%23592334&auto_play=false&show_user=true&show_comments=true&visual=true"
        )),
    };

    Ok(ResolvedProviderUrl {
        provider: ProviderId::SoundCloud,
        content_type,
        content_id: segments.join("/"),
        canonical_url: canonical,
        embed_url,
    })
}

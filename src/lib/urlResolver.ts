import type { ContentType, EmbedSpec, MediaItem, ProviderId } from "../types/domain";

const YOUTUBE_HOSTS = new Set([
  "youtube.com",
  "www.youtube.com",
  "m.youtube.com",
  "youtu.be",
  "music.youtube.com",
  "www.youtube-nocookie.com",
]);

const SPOTIFY_HOSTS = new Set(["open.spotify.com", "spotify.com"]);

const SOUNDCLOUD_HOSTS = new Set([
  "soundcloud.com",
  "www.soundcloud.com",
  "m.soundcloud.com",
  "w.soundcloud.com",
]);

const ALLOWED_IMAGE_HOSTS = new Set([
  "i.ytimg.com",
  "yt3.ggpht.com",
  "i.scdn.co",
  "mosaic.scdn.co",
  "image-cdn-ak.spotifycdn.com",
  "image-cdn-fa.spotifycdn.com",
  "i1.sndcdn.com",
  "a1.sndcdn.com",
]);

const SAFE_ID_RE = /^[A-Za-z0-9._-]{1,128}$/;

export interface ResolvedUrlInfo {
  provider: ProviderId;
  content_type: ContentType;
  content_id: string;
  canonical_url: string;
  embed_url: string | null;
}

function isLocalOrIpHost(hostname: string): boolean {
  const host = hostname.replace(/^\[|\]$/g, "").replace(/\.$/, "").toLowerCase();
  if (host === "localhost" || host.endsWith(".localhost") || host.endsWith(".local")) {
    return true;
  }
  // Block raw IPv4 and IPv6 literals for outbound provider links
  if (/^\d{1,3}(\.\d{1,3}){3}$/.test(host) || host.includes(":")) {
    return true;
  }
  return false;
}

export function sanitizeSearchQuery(raw: string): string {
  const noCtrl = Array.from(raw)
    .filter((ch) => {
      const code = ch.charCodeAt(0);
      return code >= 32 && code !== 127;
    })
    .join("");
  return noCtrl.trim().replace(/\s+/g, " ").slice(0, 200);
}

export function validateExternalUrl(raw: string): URL {
  const trimmed = raw.trim();
  if (!trimmed || trimmed.length > 2048) {
    throw new Error("URL must be between 1 and 2048 characters.");
  }
  let parsed: URL;
  try {
    parsed = new URL(trimmed);
  } catch {
    throw new Error("Malformed URL.");
  }
  if (parsed.protocol !== "https:") {
    throw new Error(`Only HTTPS URLs are permitted (got ${parsed.protocol}).`);
  }
  if (parsed.username || parsed.password) {
    throw new Error("Credentials inside URLs are forbidden.");
  }
  if (isLocalOrIpHost(parsed.hostname)) {
    throw new Error("Local or raw IP hosts are blocked by security policy.");
  }
  return parsed;
}

export function validateThumbnailUrl(raw: string | null | undefined): string | null {
  if (!raw) return null;
  try {
    const parsed = validateExternalUrl(raw);
    const host = parsed.hostname.toLowerCase();
    if (ALLOWED_IMAGE_HOSTS.has(host) || host.endsWith(".spotifycdn.com")) {
      return parsed.toString();
    }
    return null;
  } catch {
    return null;
  }
}

export function externalSearchUrl(provider: ProviderId, query: string): string {
  const q = encodeURIComponent(sanitizeSearchQuery(query));
  switch (provider) {
    case "youtube":
      return `https://www.youtube.com/results?search_query=${q}`;
    case "spotify":
      return `https://open.spotify.com/search/${q}`;
    case "soundcloud":
      return `https://soundcloud.com/search?q=${q}`;
  }
}

export function providerDisplayName(provider: ProviderId): string {
  switch (provider) {
    case "youtube":
      return "YouTube";
    case "spotify":
      return "Spotify";
    case "soundcloud":
      return "SoundCloud";
  }
}

export function providerHomeUrl(provider: ProviderId): string {
  switch (provider) {
    case "youtube":
      return "https://www.youtube.com/";
    case "spotify":
      return "https://open.spotify.com/";
    case "soundcloud":
      return "https://soundcloud.com/";
  }
}

export function parseProviderUrl(raw: string, youtubePrivacyMode = true): ResolvedUrlInfo {
  const parsed = validateExternalUrl(raw);
  const host = parsed.hostname.toLowerCase();

  if (YOUTUBE_HOSTS.has(host)) {
    const embedHost = youtubePrivacyMode ? "www.youtube-nocookie.com" : "www.youtube.com";
    const segments = parsed.pathname.split("/").filter(Boolean);
    if (host === "youtu.be") {
      const vid = segments[0];
      if (!vid || !SAFE_ID_RE.test(vid)) throw new Error("Invalid YouTube video ID.");
      return {
        provider: "youtube",
        content_type: "video",
        content_id: vid,
        canonical_url: `https://www.youtube.com/watch?v=${vid}`,
        embed_url: `https://${embedHost}/embed/${vid}?enablejsapi=1&rel=0`,
      };
    }
    const vParam = parsed.searchParams.get("v");
    if (vParam && SAFE_ID_RE.test(vParam)) {
      return {
        provider: "youtube",
        content_type: "video",
        content_id: vParam,
        canonical_url: `https://www.youtube.com/watch?v=${vParam}`,
        embed_url: `https://${embedHost}/embed/${vParam}?enablejsapi=1&rel=0`,
      };
    }
    if (segments[0] === "playlist") {
      const listId = parsed.searchParams.get("list");
      if (listId && SAFE_ID_RE.test(listId)) {
        return {
          provider: "youtube",
          content_type: "playlist",
          content_id: listId,
          canonical_url: `https://www.youtube.com/playlist?list=${listId}`,
          embed_url: `https://${embedHost}/embed/videoseries?list=${listId}&enablejsapi=1&rel=0`,
        };
      }
    }
    if (
      segments.length >= 2 &&
      (segments[0] === "shorts" || segments[0] === "embed" || segments[0] === "live")
    ) {
      const vid = segments[1];
      if (vid && SAFE_ID_RE.test(vid)) {
        return {
          provider: "youtube",
          content_type: "video",
          content_id: vid,
          canonical_url: `https://www.youtube.com/watch?v=${vid}`,
          embed_url: `https://${embedHost}/embed/${vid}?enablejsapi=1&rel=0`,
        };
      }
    }
    if (segments[0] && segments[0].startsWith("@")) {
      return {
        provider: "youtube",
        content_type: "channel",
        content_id: segments[0],
        canonical_url: `https://www.youtube.com/${segments[0]}`,
        embed_url: null,
      };
    }
    throw new Error("Unrecognized YouTube URL format.");
  }

  if (SPOTIFY_HOSTS.has(host)) {
    const rawSegs = parsed.pathname.split("/").filter(Boolean);
    const segments = rawSegs[0]?.startsWith("intl-") ? rawSegs.slice(1) : rawSegs;
    const kind = segments[0];
    const id = segments[1];
    const kindMap: Record<string, ContentType> = {
      track: "track",
      album: "album",
      playlist: "playlist",
      show: "podcast",
      episode: "episode",
      artist: "artist",
    };
    const contentType = kind ? kindMap[kind] : undefined;
    if (!kind || !contentType || !id || !SAFE_ID_RE.test(id)) {
      throw new Error("Unrecognized Spotify URL format.");
    }
    return {
      provider: "spotify",
      content_type: contentType,
      content_id: id,
      canonical_url: `https://open.spotify.com/${kind}/${id}`,
      embed_url: `https://open.spotify.com/embed/${kind}/${id}`,
    };
  }

  if (SOUNDCLOUD_HOSTS.has(host)) {
    const segments = parsed.pathname.split("/").filter(Boolean);
    if (segments.length === 0 || segments[0] === "search" || segments[0] === "discover") {
      throw new Error("SoundCloud URL must point to a track, playlist, or artist.");
    }
    const contentType: ContentType =
      segments.length >= 3 && segments[1] === "sets"
        ? "playlist"
        : segments.length === 1
          ? "artist"
          : "track";
    const canonical = `https://soundcloud.com/${segments.join("/")}`;
    return {
      provider: "soundcloud",
      content_type: contentType,
      content_id: segments.join("/"),
      canonical_url: canonical,
      embed_url:
        contentType === "artist"
          ? null
          : `https://w.soundcloud.com/player/?url=${encodeURIComponent(canonical)}&color=%23592334&auto_play=false&show_user=true&show_comments=true&show_artwork=true&visual=true`,
    };
  }

  throw new Error(`Unsupported domain '${host}'. Only YouTube, Spotify, and SoundCloud are permitted.`);
}

export function buildEmbedSpecFromItem(item: MediaItem, youtubePrivacyMode: boolean): EmbedSpec {
  if (item.provider === "youtube") {
    const host = youtubePrivacyMode ? "www.youtube-nocookie.com" : "www.youtube.com";
    if (item.content_type !== "video" && item.content_type !== "playlist") {
      throw new Error("This YouTube resource does not support embedded playback.");
    }
    const url =
      item.content_type === "playlist"
        ? `https://${host}/embed/videoseries?list=${encodeURIComponent(item.id)}&enablejsapi=1&rel=0`
        : `https://${host}/embed/${encodeURIComponent(item.id)}?enablejsapi=1&rel=0`;
    return {
      provider: "youtube",
      embed_url: url,
      allow_attributes:
        "accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share",
      title: `YouTube Player — ${item.title}`,
      aspect_ratio: "16 / 9",
      min_height_px: 320,
      attribution: "YouTube · Official IFrame Player",
      supports_event_sync: true,
      external_url: item.external_url,
      notice: "Native YouTube controls and ads remain controlled by YouTube.",
    };
  }

  if (item.provider === "spotify") {
    const kindMap: Partial<Record<ContentType, string>> = {
      track: "track",
      album: "album",
      playlist: "playlist",
      podcast: "show",
      episode: "episode",
      artist: "artist",
    };
    const kind = kindMap[item.content_type];
    if (!kind) {
      throw new Error("This Spotify resource does not support embedded playback.");
    }
    return {
      provider: "spotify",
      embed_url: `https://open.spotify.com/embed/${kind}/${encodeURIComponent(item.id)}?utm_source=lutio_media`,
      allow_attributes:
        "autoplay; clipboard-write; encrypted-media; fullscreen; picture-in-picture",
      title: `Spotify Embed — ${item.title}`,
      aspect_ratio: "16 / 9",
      min_height_px: item.content_type === "track" || item.content_type === "episode" ? 152 : 352,
      attribution: "Spotify · Official Embed Player",
      supports_event_sync: false,
      external_url: item.external_url,
      notice: "Playback depends on your Spotify login session and account eligibility.",
    };
  }

  if (item.content_type === "artist") {
    throw new Error("SoundCloud artist profiles open externally rather than in a track widget.");
  }
  return {
    provider: "soundcloud",
    embed_url: `https://w.soundcloud.com/player/?url=${encodeURIComponent(item.external_url)}&color=%23592334&auto_play=false&show_user=true&show_comments=true&show_artwork=true&visual=true`,
    allow_attributes: "autoplay",
    title: `SoundCloud Widget — ${item.title}`,
    aspect_ratio: "16 / 9",
    min_height_px: item.content_type === "playlist" ? 320 : 166,
    attribution: "SoundCloud · Official Widget API",
    supports_event_sync: true,
    external_url: item.external_url,
    notice: "SoundCloud branding and creator attribution remain visible inside the widget.",
  };
}

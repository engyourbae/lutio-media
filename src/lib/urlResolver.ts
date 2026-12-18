import type { ContentType, EmbedSpec, MediaItem, ProviderId } from "../types/domain";

const YOUTUBE_HOSTS: readonly string[] = [
  "youtube.com",
  "www.youtube.com",
  "m.youtube.com",
  "youtu.be",
  "music.youtube.com",
  "www.youtube-nocookie.com",
];

const SPOTIFY_HOSTS: readonly string[] = ["open.spotify.com", "spotify.com"];

const SOUNDCLOUD_HOSTS: readonly string[] = [
  "soundcloud.com",
  "www.soundcloud.com",
  "m.soundcloud.com",
  "w.soundcloud.com",
];

const IMAGE_HOSTS: readonly string[] = [
  "i.ytimg.com",
  "yt3.ggpht.com",
  "i.scdn.co",
  "mosaic.scdn.co",
  "image-cdn-ak.spotifycdn.com",
  "image-cdn-fa.spotifycdn.com",
  "i1.sndcdn.com",
  "a1.sndcdn.com",
];

export interface ResolvedProviderUrl {
  provider: ProviderId;
  content_type: ContentType;
  content_id: string;
  canonical_url: string;
  embed_url: string | null;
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

export function externalSearchUrl(provider: ProviderId, query: string): string {
  const encoded = encodeURIComponent(sanitizeSearchQuery(query));
  switch (provider) {
    case "youtube":
      return `https://www.youtube.com/results?search_query=${encoded}`;
    case "spotify":
      return `https://open.spotify.com/search/${encoded}`;
    case "soundcloud":
      return `https://soundcloud.com/search?q=${encoded}`;
  }
}

function hasControlChars(value: string): boolean {
  for (let i = 0; i < value.length; i += 1) {
    const code = value.charCodeAt(i);
    if (code <= 0x1f || (code >= 0x7f && code <= 0x9f)) {
      return true;
    }
  }
  return false;
}

export function sanitizeSearchQuery(raw: string): string {
  let cleaned = "";

  for (let i = 0; i < raw.length; i += 1) {
    const code = raw.charCodeAt(i);
    const isWhitespaceControl =
      code === 0x09 ||
      code === 0x0a ||
      code === 0x0b ||
      code === 0x0c ||
      code === 0x0d;
    const isNonWhitespaceControl =
      (code <= 0x1f && !isWhitespaceControl) ||
      (code >= 0x7f && code <= 0x9f);

    if (!isNonWhitespaceControl) {
      cleaned += raw.charAt(i);
    }
  }

  return cleaned.replace(/\s+/g, " ").trim().slice(0, 200).trim();
}

function isForbiddenIpv4(host: string): boolean {
  if (!/^\d{1,3}(?:\.\d{1,3}){3}$/.test(host)) {
    return false;
  }
  const parts = host.split(".").map((part) => Number(part));
  if (parts.length !== 4 || parts.some((n) => !Number.isInteger(n) || n < 0 || n > 255)) {
    return false;
  }
  const a = parts[0];
  const b = parts[1];
  if (a === undefined || b === undefined) {
    return false;
  }
  return (
    a === 0 ||
    a === 10 ||
    (a === 100 && b >= 64 && b <= 127) ||
    a === 127 ||
    (a === 169 && b === 254) ||
    (a === 172 && b >= 16 && b <= 31) ||
    (a === 192 && b === 168) ||
    a >= 224
  );
}

function isForbiddenIpv6(host: string): boolean {
  if (!host.includes(":")) {
    return false;
  }
  if (host === "::" || host === "::1") {
    return true;
  }
  const mappedDotted = host.match(/^::ffff:(\d{1,3}(?:\.\d{1,3}){3})$/);
  if (mappedDotted && mappedDotted[1] !== undefined) {
    return isForbiddenIpv4(mappedDotted[1]);
  }
  const mappedHex = host.match(/^::ffff:([0-9a-f]{1,4}):([0-9a-f]{1,4})$/);
  if (mappedHex && mappedHex[1] !== undefined && mappedHex[2] !== undefined) {
    const hi = parseInt(mappedHex[1], 16);
    const lo = parseInt(mappedHex[2], 16);
    const v4 = `${(hi >> 8) & 0xff}.${hi & 0xff}.${(lo >> 8) & 0xff}.${lo & 0xff}`;
    return isForbiddenIpv4(v4);
  }
  const firstHextet = host.split(":")[0] ?? "";
  if (/^[0-9a-f]{1,4}$/.test(firstHextet)) {
    const value = parseInt(firstHextet, 16);
    if (
      (value & 0xfe00) === 0xfc00 ||
      (value & 0xffc0) === 0xfe80 ||
      (value & 0xff00) === 0xff00
    ) {
      return true;
    }
  }
  return false;
}

function isForbiddenHost(rawHost: string): boolean {
  let lower = rawHost.toLowerCase();
  if (lower.startsWith("[") && lower.endsWith("]")) {
    lower = lower.slice(1, -1);
  }
  while (lower.endsWith(".")) {
    lower = lower.slice(0, -1);
  }
  if (lower === "localhost" || lower.endsWith(".localhost") || lower.endsWith(".local")) {
    return true;
  }
  return isForbiddenIpv4(lower) || isForbiddenIpv6(lower);
}

function hostMatches(host: string, allowed: readonly string[]): boolean {
  return allowed.includes(host);
}

function isSafeIdSegment(id: string): boolean {
  return (
    id.length > 0 &&
    id.length <= 128 &&
    id !== "." &&
    id !== ".." &&
    /^[A-Za-z0-9._-]+$/.test(id)
  );
}

function getPathSegments(parsed: URL): string[] {
  return parsed.pathname.split("/").filter((seg) => seg.length > 0);
}

export function validateExternalUrl(raw: string): URL {
  const trimmed = raw.trim();
  if (trimmed.length === 0 || trimmed.length > 2048) {
    throw new Error("URL must be between 1 and 2048 characters.");
  }
  if (hasControlChars(trimmed)) {
    throw new Error("URL contains forbidden control characters.");
  }

  let parsed: URL;
  try {
    parsed = new URL(trimmed);
  } catch {
    throw new Error("Malformed URL.");
  }

  if (parsed.protocol !== "https:") {
    throw new Error(`Only HTTPS URLs are permitted, got '${parsed.protocol}'.`);
  }
  if (parsed.username !== "" || parsed.password !== "") {
    throw new Error("Credentials inside URLs are forbidden.");
  }
  if (!parsed.hostname || isForbiddenHost(parsed.hostname)) {
    throw new Error("Loopback, private IP, or local hosts are forbidden.");
  }

  return parsed;
}

export function validateThumbnailUrl(raw?: string | null): string | null {
  if (!raw) {
    return null;
  }
  let parsed: URL;
  try {
    parsed = validateExternalUrl(raw);
  } catch {
    return null;
  }
  const host = parsed.hostname.toLowerCase();
  if (hostMatches(host, IMAGE_HOSTS) || host.endsWith(".spotifycdn.com")) {
    return parsed.toString();
  }
  return null;
}

function parseYouTubeUrl(parsed: URL, privacyMode: boolean): ResolvedProviderUrl {
  const host = parsed.hostname.toLowerCase();
  const embedHost = privacyMode ? "www.youtube-nocookie.com" : "www.youtube.com";
  const segments = getPathSegments(parsed);
  const first = segments[0];
  const second = segments[1];

  if (host === "youtu.be") {
    if (!first) {
      throw new Error("Missing YouTube video ID.");
    }
    if (!isSafeIdSegment(first)) {
      throw new Error("Invalid YouTube video ID.");
    }
    return {
      provider: "youtube",
      content_type: "video",
      content_id: first,
      canonical_url: `https://www.youtube.com/watch?v=${first}`,
      embed_url: `https://${embedHost}/embed/${first}?enablejsapi=1&rel=0`,
    };
  }

  const videoParam = parsed.searchParams.get("v");
  if (videoParam !== null) {
    if (!isSafeIdSegment(videoParam)) {
      throw new Error("Invalid YouTube video ID.");
    }
    return {
      provider: "youtube",
      content_type: "video",
      content_id: videoParam,
      canonical_url: `https://www.youtube.com/watch?v=${videoParam}`,
      embed_url: `https://${embedHost}/embed/${videoParam}?enablejsapi=1&rel=0`,
    };
  }

  if (first === "playlist") {
    const listId = parsed.searchParams.get("list");
    if (listId !== null && isSafeIdSegment(listId)) {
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
    (first === "shorts" || first === "embed" || first === "live") &&
    second !== undefined &&
    isSafeIdSegment(second)
  ) {
    return {
      provider: "youtube",
      content_type: "video",
      content_id: second,
      canonical_url: `https://www.youtube.com/watch?v=${second}`,
      embed_url: `https://${embedHost}/embed/${second}?enablejsapi=1&rel=0`,
    };
  }

  if (first !== undefined && /^@[A-Za-z0-9._-]{1,100}$/.test(first)) {
    return {
      provider: "youtube",
      content_type: "channel",
      content_id: first,
      canonical_url: `https://www.youtube.com/${first}`,
      embed_url: null,
    };
  }

  throw new Error(
    "Unrecognized YouTube URL format (expected video, short, playlist, or channel)."
  );
}

function parseSpotifyUrl(parsed: URL): ResolvedProviderUrl {
  const segments = getPathSegments(parsed);
  if (segments[0]?.startsWith("intl-")) {
    segments.shift();
  }
  const kind = segments[0];
  const id = segments[1];

  if (kind !== undefined && id !== undefined) {
    let contentType: ContentType;
    switch (kind) {
      case "track":
        contentType = "track";
        break;
      case "album":
        contentType = "album";
        break;
      case "playlist":
        contentType = "playlist";
        break;
      case "episode":
        contentType = "episode";
        break;
      case "show":
        contentType = "podcast";
        break;
      case "artist":
        contentType = "artist";
        break;
      default:
        throw new Error(`Unsupported Spotify content type '${kind}'.`);
    }

    if (!isSafeIdSegment(id)) {
      throw new Error("Invalid Spotify content ID.");
    }

    return {
      provider: "spotify",
      content_type: contentType,
      content_id: id,
      canonical_url: `https://open.spotify.com/${kind}/${id}`,
      embed_url: `https://open.spotify.com/embed/${kind}/${id}`,
    };
  }

  throw new Error(
    "Unrecognized Spotify URL format (expected track, album, playlist, show, episode, or artist)."
  );
}

function parseSoundCloudUrl(parsed: URL): ResolvedProviderUrl {
  const segments = getPathSegments(parsed);
  const first = segments[0];
  const second = segments[1];

  if (!first) {
    throw new Error("SoundCloud URL must reference a track, playlist, or artist.");
  }
  if (first === "search" || first === "discover") {
    throw new Error("SoundCloud search/discover pages cannot be embedded.");
  }
  if (!segments.every((seg) => isSafeIdSegment(seg))) {
    throw new Error("Invalid SoundCloud URL path segment.");
  }

  const contentType: ContentType =
    segments.length >= 3 && second === "sets"
      ? "playlist"
      : segments.length === 1
        ? "artist"
        : "track";

  const contentId = segments.join("/");
  const canonicalUrl = `https://soundcloud.com/${contentId}`;
  const encoded = encodeURIComponent(canonicalUrl);
  const embedUrl =
    contentType === "artist"
      ? null
      : `https://w.soundcloud.com/player/?url=${encoded}&color=%23592334&auto_play=false&show_user=true&show_comments=true&visual=true`;

  return {
    provider: "soundcloud",
    content_type: contentType,
    content_id: contentId,
    canonical_url: canonicalUrl,
    embed_url: embedUrl,
  };
}

export function parseProviderUrl(raw: string, youtubePrivacyMode = true): ResolvedProviderUrl {
  const parsed = validateExternalUrl(raw);
  const host = parsed.hostname.toLowerCase();

  if (hostMatches(host, YOUTUBE_HOSTS)) {
    return parseYouTubeUrl(parsed, youtubePrivacyMode);
  }
  if (hostMatches(host, SPOTIFY_HOSTS)) {
    return parseSpotifyUrl(parsed);
  }
  if (hostMatches(host, SOUNDCLOUD_HOSTS)) {
    return parseSoundCloudUrl(parsed);
  }

  throw new Error(`Host '${host}' is not an official YouTube, Spotify, or SoundCloud domain.`);
}

function spotifyEmbedKind(contentType: ContentType): string | null {
  switch (contentType) {
    case "track":
      return "track";
    case "album":
      return "album";
    case "playlist":
      return "playlist";
    case "podcast":
      return "show";
    case "episode":
      return "episode";
    case "artist":
      return "artist";
    default:
      return null;
  }
}

export function buildEmbedSpecFromItem(item: MediaItem, youtubePrivacyMode = true): EmbedSpec {
  const safeExternalUrl = validateExternalUrl(item.external_url).toString();

  if (item.provider === "youtube") {
    if (!isSafeIdSegment(item.id)) {
      throw new Error("Invalid YouTube content ID.");
    }
    const host = youtubePrivacyMode ? "www.youtube-nocookie.com" : "www.youtube.com";
    let embedUrl: string;
    if (item.content_type === "video") {
      embedUrl = `https://${host}/embed/${item.id}?enablejsapi=1&rel=0`;
    } else if (item.content_type === "playlist") {
      embedUrl = `https://${host}/embed/videoseries?list=${item.id}&enablejsapi=1&rel=0`;
    } else {
      throw new Error(`Embedding '${item.content_type}' is not supported for YouTube.`);
    }

    return {
      provider: "youtube",
      embed_url: embedUrl,
      allow_attributes:
        "accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share",
      title: `YouTube Player — ${item.title}`,
      aspect_ratio: "16 / 9",
      min_height_px: 320,
      attribution: "YouTube · Official IFrame Player",
      supports_event_sync: true,
      external_url: safeExternalUrl,
      notice: "Native YouTube controls and ads remain controlled by YouTube.",
    };
  }

  if (item.provider === "spotify") {
    const kind = spotifyEmbedKind(item.content_type);
    if (!kind) {
      throw new Error(`Embedding '${item.content_type}' is not supported for Spotify.`);
    }
    if (!isSafeIdSegment(item.id)) {
      throw new Error("Invalid Spotify content ID.");
    }
    const minHeight =
      item.content_type === "track" || item.content_type === "episode" ? 152 : 352;

    return {
      provider: "spotify",
      embed_url: `https://open.spotify.com/embed/${kind}/${item.id}?utm_source=lutio_media`,
      allow_attributes: "autoplay; clipboard-write; encrypted-media; fullscreen; picture-in-picture",
      title: `Spotify Embed — ${item.title}`,
      aspect_ratio: "16 / 9",
      min_height_px: minHeight,
      attribution: "Spotify · Official Embed Player",
      supports_event_sync: false,
      external_url: safeExternalUrl,
      notice: "Playback availability depends on your Spotify login session and account eligibility.",
    };
  }

  if (item.content_type === "artist") {
    throw new Error("Embedding artist pages is not supported for SoundCloud.");
  }
  const externalParsed = new URL(safeExternalUrl);
  if (!hostMatches(externalParsed.hostname.toLowerCase(), SOUNDCLOUD_HOSTS)) {
    throw new Error("Expected an official SoundCloud URL for widget embed.");
  }
  const encoded = encodeURIComponent(safeExternalUrl);

  return {
    provider: "soundcloud",
    embed_url: `https://w.soundcloud.com/player/?url=${encoded}&color=%23592334&auto_play=false&show_user=true&show_comments=true&show_artwork=true&visual=true`,
    allow_attributes: "autoplay",
    title: `SoundCloud Widget — ${item.title}`,
    aspect_ratio: "16 / 9",
    min_height_px: item.content_type === "playlist" ? 320 : 166,
    attribution: "SoundCloud · Official Widget API",
    supports_event_sync: true,
    external_url: safeExternalUrl,
    notice: "SoundCloud branding and creator attribution remain visible inside the widget.",
  };
}

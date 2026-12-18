import { describe, expect, it } from "vitest";
import {
  buildEmbedSpecFromItem,
  externalSearchUrl,
  parseProviderUrl,
  sanitizeSearchQuery,
  validateExternalUrl,
  validateThumbnailUrl,
} from "../lib/urlResolver";

describe("urlResolver security and parsing", () => {
  it("blocks dangerous schemes, userinfo, loopback, and spoofed hosts", () => {
    expect(() => validateExternalUrl("http://www.youtube.com/watch?v=abc")).toThrow();
    expect(() => validateExternalUrl("javascript:alert(1)")).toThrow();
    expect(() => validateExternalUrl("https://user:pass@open.spotify.com/track/1")).toThrow();
    expect(() => validateExternalUrl("https://127.0.0.1/admin")).toThrow();
    expect(() => validateExternalUrl("https://localhost:8080")).toThrow();
    expect(() => parseProviderUrl("https://youtube.com.evil.example/watch?v=abc")).toThrow();
  });

  it("parses official YouTube, Spotify, and SoundCloud links into embeds", () => {
    const yt = parseProviderUrl("https://youtu.be/dQw4w9WgXcQ", true);
    expect(yt.provider).toBe("youtube");
    expect(yt.embed_url).toContain("youtube-nocookie.com/embed/dQw4w9WgXcQ");

    const sp = parseProviderUrl("https://open.spotify.com/intl-id/track/4uLU6hMCjMI75M1A2tKUQC");
    expect(sp.provider).toBe("spotify");
    expect(sp.content_type).toBe("track");
    expect(sp.embed_url).toBe("https://open.spotify.com/embed/track/4uLU6hMCjMI75M1A2tKUQC");

    const sc = parseProviderUrl("https://soundcloud.com/forss/flickermood");
    expect(sc.provider).toBe("soundcloud");
    expect(sc.embed_url).toContain("https://w.soundcloud.com/player/?url=");
  });

  it("sanitizes search queries and filters thumbnails to official CDNs", () => {
    expect(sanitizeSearchQuery("  lofi\n\tbeats  ")).toBe("lofi beats");
    expect(validateThumbnailUrl("https://i.ytimg.com/vi/abc/hqdefault.jpg")).toBeTruthy();
    expect(validateThumbnailUrl("https://evil.example/tracker.png")).toBeNull();
    expect(externalSearchUrl("youtube", "rust lang")).toBe(
      "https://www.youtube.com/results?search_query=rust%20lang"
    );
  });

  it("builds official embed spec without covering controls", () => {
    const spec = buildEmbedSpecFromItem(
      {
        id: "abc123",
        provider: "spotify",
        content_type: "track",
        title: "Demo Track",
        creator: "Artist",
        creator_url: null,
        thumbnail_url: null,
        external_url: "https://open.spotify.com/track/abc123",
        embed_url: null,
        attribution: "Spotify",
        published_at: null,
        duration_ms: null,
      },
      true
    );
    expect(spec.embed_url).toContain("https://open.spotify.com/embed/track/abc123");
    expect(spec.min_height_px).toBe(152);
  });
});

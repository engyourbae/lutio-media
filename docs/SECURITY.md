# Security Model

## Core Controls

- **HTTPS-only outbound policy:** `validate_external_url` rejects `http:`, `javascript:`, `file:`, `data:`, embedded `user:pass@` credentials, control characters, loopback (`127.0.0.1`, `::1`, `localhost`), and private/link-local IP ranges.
- **Provider host allowlist:** Exact matching against official YouTube, Spotify, and SoundCloud domains blocks spoofing (e.g., `youtube.com.evil.example`).
- **Thumbnail host allowlist:** Only official provider CDNs (`i.ytimg.com`, `yt3.ggpht.com`, `i.scdn.co`, `mosaic.scdn.co`, `*.spotifycdn.com`, `i1.sndcdn.com`, `a1.sndcdn.com`) are accepted.
- **Origin-verified `postMessage` listeners:** YouTube and SoundCloud embed wrappers verify `event.origin` strictly before parsing JSON playback events.
- **Encrypted secret vault:** Session API keys and OAuth tokens are encrypted with AES-256-GCM (96-bit random nonce, zeroized 256-bit key) in `lutio-security::AesGcmVault`. Raw credentials are never logged (`redact_secret`) and never saved in SQLite `provider_configs`.
- **PKCE S256 & CSRF State:** RFC 7636 PKCE verifier/challenge generation and constant-time state comparison are implemented in `lutio-security::pkce`.
- **Minimal Tauri 2 capabilities:** `src-tauri/capabilities/default.json` grants only `core:default` and `opener:default`, with `freezePrototype: true` in `tauri.conf.json`. No unrestricted shell execution is exposed.
- **Strict CSP:** No `unsafe-inline` or `unsafe-eval` in `script-src`; `object-src 'none'`; `base-uri 'self'`; `form-action 'none'`; `frame-ancestors 'none'` via HTTP headers in `public/_headers`.
- **No unsafe Rust:** Workspace lint forbids `unsafe_code` (`unsafe_code = "forbid"`).
- **Parameterized SQL:** All SQLx queries use runtime `.bind(...)` parameters exclusively.
- **Safe Service Worker:** `public/sw.js` caches only same-origin static shell files; external APIs, OAuth callbacks, tokens, audio/video streams, and iframes are never cached.

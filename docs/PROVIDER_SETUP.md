# Provider Setup Guide

Luti'O Media supports official embeds and URL resolution immediately without credentials. Add optional credentials only for authorized API search.

## 1. YouTube
- **Works out of the box:** Official YouTube IFrame Player API (`youtube-nocookie.com` privacy mode enabled by default) and oEmbed URL resolution.
- **Optional authorized search:**
  1. Create a project in Google Cloud Console and enable **YouTube Data API v3**.
  2. Create an API key restricted to YouTube Data API v3.
  3. Set `YOUTUBE_API_KEY=<your_key>` in `.env` or enter it in Desktop **Settings → Provider Management** (stored encrypted in session vault).
- **Compliance:** Native controls, YouTube branding, and YouTube ads remain intact and unobstructed.

## 2. Spotify
- **Works out of the box:** Official Spotify Embeds (`open.spotify.com/embed/...`) and oEmbed preview resolution.
- **Optional authorized search:**
  1. Register an app in the Spotify Developer Dashboard with redirect URI `http://127.0.0.1:43127/callback`.
  2. Use OAuth 2.0 Authorization Code Flow with PKCE (`lutio-security::generate_pkce_pair` / `init_pkce_challenge` Tauri command). Never embed a client secret inside client binaries or `VITE_*` variables.
  3. Provide the resulting session access token via `SPOTIFY_ACCESS_TOKEN` or Desktop Settings.
- **Account eligibility & SDK note:** Playback inside Spotify Embeds depends on login state and account tier. Full Web Playback SDK playback is policy-gated (requires eligible Spotify Premium account and developer compliance approval) and is explicitly flagged as such in Luti'O Media.

## 3. SoundCloud
- **Works out of the box:** Official SoundCloud Widget iframe (`w.soundcloud.com/player`) and oEmbed resolution.
- **Optional authorized search:**
  1. Register an authorized app with SoundCloud to obtain OAuth access credentials for `https://api.soundcloud.com`.
  2. Set `SOUNDCLOUD_ACCESS_TOKEN` or enter your session token in Desktop Settings.
- **Strict policy:** Luti'O Media never queries undocumented endpoints (such as `api-v2`). Creator attribution and SoundCloud branding remain visible inside the widget.

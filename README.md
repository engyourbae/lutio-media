# Luti'O Media

**One Hub. All Your Entertainment.**

Luti'O Media is a modular, lightweight, official-API entertainment hub designed with **Rust + Tauri 2** (Windows Desktop) and **TypeScript + React + Vite + Tailwind CSS + PWA** (Web / Installable Android via Chrome).

It connects official **YouTube**, **Spotify**, and **SoundCloud** integrations under one dark-burgundy UI without scraping private endpoints, downloading streams, blocking third-party ads, or injecting its own ads.

---

## Brand Palette

| Token | Hex | Usage |
|---|---|---|
| Burgundy (Primary) | `#592334` | Primary actions, active navigation, emblem |
| Deep Dark Background | `#101014` | Application shell background |
| Surface | `#19191F` | Cards, panels, dock containers |
| Rose Accent | `#B66B82` | Highlights, focus rings, icons |
| Primary Text | `#F5F2F3` | Headings & readable body copy |
| Secondary Text | `#A7A0A4` | Metadata, hints, captions |

---

## Architecture Overview

```text
lutio-media/
├── crates/
│   ├── lutio-core/       # Domain models, MediaProvider trait, structured LutioError (WASM-safe)
│   ├── lutio-security/   # HTTPS URL allowlist, CSP, query sanitizer, PKCE S256, AES-256-GCM vault
│   ├── lutio-storage/    # SQLx + SQLite, migrations, indexes, bounded cache, corruption recovery
│   ├── lutio-services/   # Independent YouTube, Spotify & SoundCloud adapters + lazy ProviderRegistry
│   ├── lutio-search/     # Async fan-out search orchestrator, timeout/failure isolation, LRU TTL cache
│   └── lutio-wasm/       # wasm-bindgen exports for browser URL validation, query cleanup & PKCE
├── src-tauri/            # Tauri 2 desktop shell, strict capabilities, IPC commands, icons
├── src/                  # React + Strict TypeScript + Tailwind frontend (Desktop & PWA parity)
│   ├── components/       # Reusable UI + official YouTube/Spotify/SoundCloud embed adapters
│   ├── lib/              # Dual-runtime bridge (Tauri IPC vs IndexedDB/oEmbed), i18n (EN/ID)
│   ├── pages/            # Lazy-loaded Home, Discover, Search, Provider, Library, History, Settings
│   ├── state/            # 6 isolated state modules (app, prefs, provider, library, search, playback)
│   └── __tests__/        # Vitest unit & component tests
├── public/               # PWA manifest, Service Worker (static-only), security _headers, icons
├── scripts/              # PWA checks, security static sweep, Windows startup/RAM measurement script
├── docs/                 # Architecture, Security, Provider Setup, Benchmarks, Install, Privacy
└── .github/workflows/    # CI, Windows release (NSIS/MSI/portable zip), PWA deployment
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the acyclic crate dependency graph.

---

## Prerequisites

- **Rust** `stable` (`>= 1.78`) with `rustfmt`, `clippy`, and `wasm32-unknown-unknown` target
- **Node.js** `>= 20` and `npm`
- **Windows desktop builds:** WebView2 Runtime (bundled via downloadBootstrapper) & MSVC Build Tools
- **Linux CI/dev builds:** `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`, `libssl-dev`
- **Optional WASM build:** `wasm-pack`

---

## Quick Start

```bash
# 1. Copy env template (all keys are optional; embeds work out of the box)
cp .env.example .env

# 2. Install frontend dependencies
npm install

# 3. Run Web/PWA dev server
npm run dev

# 4. Run Tauri 2 Desktop dev app (requires Rust + WebView2/WebKitGTK)
npm run tauri:dev
```

---

## Build & Verification Commands

```bash
# Frontend quality & build
npm run lint
npm run typecheck
npm test
npm run check:pwa
npm run check:security
npm run build

# Rust workspace quality & tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check -p lutio-wasm --target wasm32-unknown-unknown

# Optional WASM bundle for browser usage
npm run wasm:build

# Desktop production build (Windows NSIS/MSI installers)
npm run tauri:build

# Executable micro-benchmarks (no fabricated numbers)
cargo run -p lutio-storage --release --example bench_storage
cargo run -p lutio-search --release --example bench_search
```

---

## Provider Setup & Compliance

Official embeds & URL resolution work immediately without API keys. To unlock authorized API search inside the desktop runtime, follow [docs/PROVIDER_SETUP.md](docs/PROVIDER_SETUP.md):
- **YouTube:** YouTube Data API v3 key (`YOUTUBE_API_KEY`) + IFrame Player API (`youtube-nocookie.com` optional).
- **Spotify:** OAuth PKCE (`SPOTIFY_CLIENT_ID`) for Web API search; official Embed player respects login state & account eligibility. Web Playback SDK is flagged as policy-gated.
- **SoundCloud:** Authorized OAuth token for official `api.soundcloud.com/tracks` search; official Widget API preserves creator & SoundCloud attribution. Undocumented `api-v2` is never called.

---

## Privacy & Ad Policy

Luti'O Media inserts **zero** advertisements of its own and **never** blocks, hides, or interferes with provider-controlled advertisements, branding, cookies, or login prompts inside embedded players. See [docs/PRIVACY_AND_ADS.md](docs/PRIVACY_AND_ADS.md).

---

## Current Verification Status (Honest Disclosure)

When this repository archive was generated inside an isolated Python environment without `rustc`, `cargo`, `node`, `npm`, or live network access:
- **Verified in sandbox:** Archive structure, JSON syntax, balanced delimiters, TypeScript/Rust cross-references, security pattern sweep, real binary PNG/ICO icon generation, and manifest/SW consistency.
- **NOT yet executed in sandbox (must run on target machine / GitHub Actions):** `cargo fmt`, `cargo clippy`, `cargo test --workspace`, `cargo check -p lutio-wasm`, `npm install`, `npm run typecheck`, `npm test`, `npm run build`, `tauri build`, live OAuth/API calls, and runtime startup/RAM benchmarks.
- No benchmark figures are fabricated anywhere in this repository. See [docs/BENCHMARKS.md](docs/BENCHMARKS.md).

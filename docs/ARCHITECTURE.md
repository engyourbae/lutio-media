# Architecture

## Acyclic Rust Crate Graph

```text
lutio-core (zero network/SQL/Tauri deps, WASM-safe)
   ▲
   ├── lutio-security (default-features=false is WASM-safe)
   │      ▲
   │      ├── lutio-storage (SQLx + SQLite, migrations, bounded cache, recovery)
   │      ├── lutio-services (YouTube, Spotify, SoundCloud adapters + lazy registry)
   │      │      ▲
   │      │      └── lutio-search (async fan-out, Semaphore, timeouts, LRU TTL cache)
   └── lutio-wasm (depends on lutio-core + lutio-security without native-crypto)

src-tauri (wires all 5 native crates via Tauri 2 IPC commands)
```

## Runtime Parity: Desktop vs PWA

| Layer | Tauri 2 Desktop | Web / PWA |
|---|---|---|
| UI & State | React 18 + Strict TS + 6 Context modules | Same shared codebase |
| Local Persistence | SQLite via SQLx (`WAL`, FK, indexes, corruption recovery) | IndexedDB (`lutio_media_pwa`) with memory fallback |
| Secret Storage | AES-256-GCM in-session `AesGcmVault` (extensible to OS keyring/DPAPI) | No API secrets stored in browser bundles |
| URL & Embed Validation | `lutio-security` (Rust) | Mirrored `src/lib/urlResolver.ts` + optional `lutio-wasm` |
| External Navigation | Validated Rust `open_external_url` + `tauri-plugin-opener` | Validated HTTPS `window.open(..., "noopener,noreferrer")` |
| Offline Shell | Local bundled assets inside WebView2 | Service Worker (`public/sw.js`) static-shell only |

## Startup & Memory Strategy

1. **Zero network I/O at startup:** `ProviderRegistry::from_env` constructs clients lazily without probing remote services.
2. **Route-level code splitting:** Every major page is loaded via `React.lazy` + `Suspense`.
3. **Zero background player instances:** Embedded iframes mount only when a user opens an item and unmount completely when `PlayerDock` closes.
4. **Bounded caches:** Both SQLite `response_cache` and in-memory `BoundedTtlCache` enforce explicit entry limits and TTL expiry.
5. **Bounded concurrency:** `SearchEngine` caps parallel provider calls via `tokio::sync::Semaphore` and enforces 8-second per-provider timeouts.

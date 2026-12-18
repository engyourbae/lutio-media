# Performance Benchmarks

> **Zero Fabricated Metrics Policy:** No numbers below are pre-filled. All values remain **Not yet measured** until executed on real target hardware.

## Measurable Targets & Methodology

| Metric | Target Hardware | Command / Tool | Result |
|---|---|---|---|
| Windows Release Binary Size | Windows 10/11 x64 | `scripts/measure-startup.ps1` | Not yet measured |
| Cold Startup to Window Ready | Windows 10/11 x64 | `scripts/measure-startup.ps1` | Not yet measured |
| Idle RAM (`WorkingSet64` + WebView2 note) | Windows 10/11 x64 | `scripts/measure-startup.ps1` | Not yet measured |
| SQLite 250-item batch insert / list | Host OS (Release) | `cargo run -p lutio-storage --release --example bench_storage` | Not yet measured |
| Registry lazy-init + 1000x suggestion filter | Host OS (Release) | `cargo run -p lutio-search --release --example bench_search` | Not yet measured |
| Frontend production bundle (gzip) | Node 20+ | `npm run build` | Not yet measured |
| PWA Lighthouse Performance/PWA | Chrome | DevTools Lighthouse on deployed HTTPS origin | Not yet measured |

## How to Record Real Results

1. Run `npm run tauri:build` on Windows 10/11.
2. Execute `pwsh ./scripts/measure-startup.ps1`.
3. Execute both Rust benchmark examples in `--release` mode.
4. Paste raw console outputs with OS version, CPU, RAM, and commit SHA into this document.

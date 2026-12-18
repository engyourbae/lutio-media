# Installation Guide

## Windows Desktop (Tauri 2)

1. **Installer (NSIS / MSI):** Download `Luti'O Media_*.exe` (NSIS) or `.msi` from GitHub Actions `windows-release` artifacts and run it. WebView2 Runtime is downloaded automatically if absent (`downloadBootstrapper`).
2. **Portable Executable:** Extract `lutio-media-windows-portable.zip` (containing `lutio-media.exe`) to any folder and launch directly. Local SQLite data is stored under the OS app data directory (`io.lutiomedia.app`).

## Web & PWA (Desktop Browsers)

1. Deploy `dist/` to any HTTPS static host supporting `public/_headers` (Cloudflare Pages, Netlify, GitHub Pages).
2. Open the HTTPS URL in Chrome, Edge, or Brave.
3. Click the **Install App** banner or the browser address-bar install icon.

## Android (via Installable PWA)

1. Open the deployed HTTPS URL in **Chrome for Android**.
2. Tap the **Install App** prompt or menu **⋮ → Install app / Add to Home screen**.
3. Luti'O Media runs standalone with offline shell support for local library and settings. External embeds require an active internet connection.

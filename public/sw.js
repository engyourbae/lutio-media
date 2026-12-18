/* Luti'O Media Service Worker
 * Strictly caches ONLY same-origin static application shell assets.
 * NEVER caches protected media streams, OAuth/token responses, third-party APIs, or provider embeds.
 */
const SHELL_CACHE = "lutio-shell-v2";
const STATIC_CACHE = "lutio-static-v2";
const APP_INDEX_URL = new URL("./index.html", self.location.href).href;

const SHELL_ASSETS = [
  "./",
  "./index.html",
  "./manifest.webmanifest",
  "./icons/lutio-mark.svg",
  "./icons/favicon-32x32.png",
  "./icons/icon-192x192.png",
  "./icons/icon-512x512.png",
  "./icons/maskable-512x512.png"
];

// Never intercept or cache external origins or auth/media endpoints.
function isCacheEligible(request) {
  if (request.method !== "GET") return false;
  let url;
  try {
    url = new URL(request.url);
  } catch {
    return false;
  }
  if (url.origin !== self.location.origin) return false;
  if (url.pathname.startsWith("/api/")) return false;
  if (url.pathname.includes("oauth") || url.pathname.includes("token") || url.pathname.includes("callback")) {
    return false;
  }
  const dest = request.destination;
  if (dest === "audio" || dest === "video" || dest === "iframe") return false;
  return true;
}

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches.open(SHELL_CACHE).then((cache) => cache.addAll(SHELL_ASSETS))
  );
  self.skipWaiting();
});

self.addEventListener("activate", (event) => {
  const validCaches = new Set([SHELL_CACHE, STATIC_CACHE]);
  event.waitUntil(
    caches.keys().then((keys) =>
      Promise.all(
        keys
          .filter((key) => !validCaches.has(key))
          .map((key) => caches.delete(key))
      )
    )
  );
  self.clients.claim();
});

self.addEventListener("fetch", (event) => {
  if (!isCacheEligible(event.request)) return;

  // Navigation requests: network first with offline app shell fallback.
  if (event.request.mode === "navigate") {
    event.respondWith(
      fetch(event.request)
        .then((response) => {
          if (response.ok) {
            const copy = response.clone();
            caches.open(SHELL_CACHE).then((cache) => cache.put(APP_INDEX_URL, copy));
          }
          return response;
        })
        .catch(() => caches.match(APP_INDEX_URL))
    );
    return;
  }

  // Same-origin static assets: stale-while-revalidate.
  event.respondWith(
    caches.match(event.request).then((cached) => {
      const networkFetch = fetch(event.request)
        .then((response) => {
          if (response.ok && response.type === "basic") {
            const copy = response.clone();
            caches.open(STATIC_CACHE).then((cache) => cache.put(event.request, copy));
          }
          return response;
        })
        .catch(() => cached);
      return cached || networkFetch;
    })
  );
});

self.addEventListener("message", (event) => {
  if (event.data && event.data.type === "LUTIO_CLEAR_CACHE") {
    event.waitUntil(
      caches.delete(STATIC_CACHE).then(() => {
        if (event.ports && event.ports[0]) {
          event.ports[0].postMessage({ cleared: true });
        }
      })
    );
  }
});

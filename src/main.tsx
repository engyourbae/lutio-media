import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
import "./index.css";
import { isTauriRuntime } from "./lib/platform";

// Register Service Worker only on Web/PWA HTTPS origins (never inside Tauri local protocol).
if (!isTauriRuntime() && "serviceWorker" in navigator) {
  window.addEventListener("load", () => {
    const baseUrl = import.meta.env.BASE_URL;
    void navigator.serviceWorker
      .register(`${baseUrl}sw.js`, { scope: baseUrl })
      .catch(() => {
        // Non-fatal in restricted browsing contexts
      });
  });
}

const rootEl = document.getElementById("root");
if (rootEl) {
  createRoot(rootEl).render(
    <StrictMode>
      <App />
    </StrictMode>
  );
}

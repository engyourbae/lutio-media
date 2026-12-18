import fs from "node:fs";
import path from "node:path";

const root = process.cwd();
const manifestPath = path.join(root, "public", "manifest.webmanifest");
const swPath = path.join(root, "public", "sw.js");
const headersPath = path.join(root, "public", "_headers");

const manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
const requiredFields = ["name", "short_name", "start_url", "display", "background_color", "theme_color", "icons"];
for (const field of requiredFields) {
  if (!manifest[field]) {
    throw new Error(`PWA manifest missing required field: ${field}`);
  }
}

for (const icon of manifest.icons) {
  const iconFile = path.join(root, "public", icon.src.replace(/^\//, ""));
  if (!fs.existsSync(iconFile)) {
    throw new Error(`PWA icon file missing: ${iconFile}`);
  }
}

const sw = fs.readFileSync(swPath, "utf8");
if (!sw.includes("url.origin !== self.location.origin")) {
  throw new Error("Service worker must restrict caching to same-origin static assets only.");
}
if (!fs.existsSync(headersPath)) {
  throw new Error("Missing public/_headers security header config for PWA hosting.");
}

console.log("PWA checks passed: manifest, icons, SW origin policy, and _headers verified.");

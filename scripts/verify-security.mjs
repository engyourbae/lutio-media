import fs from "node:fs";
import path from "node:path";

const root = process.cwd();
const bannedPatterns = [
  { re: /api-v2\.soundcloud\.com/i, msg: "Undocumented SoundCloud api-v2 endpoint forbidden" },
  { re: /yt-dlp|youtube-dl/i, msg: "Stream downloaders forbidden" },
  { re: /dangerouslySetInnerHTML/, msg: "dangerouslySetInnerHTML forbidden" },
  { re: /eval\(/, msg: "eval() forbidden" },
  { re: /new Function\(/, msg: "new Function() forbidden" },
  { re: /unsafe-eval/, msg: "CSP unsafe-eval forbidden" },
];

function walk(dir) {
  const entries = fs.readdirSync(dir, { withFileTypes: true });
  const files = [];
  for (const entry of entries) {
    if (["node_modules", "target", "dist", ".git", "docs"].includes(entry.name)) continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) files.push(...walk(full));
    else if (/\.(ts|tsx|js|mjs|rs|json|html)$/.test(entry.name)) files.push(full);
  }
  return files;
}

const violations = [];
for (const file of walk(root)) {
  const rel = path.relative(root, file).replace(/\\/g, "/");
  if (rel === "scripts/verify-security.mjs") continue;
  const content = fs.readFileSync(file, "utf8");
  for (const rule of bannedPatterns) {
    if (rule.re.test(content)) {
      violations.push(`${rel}: ${rule.msg}`);
    }
  }
}

if (violations.length > 0) {
  console.error("Security policy violations:\n" + violations.join("\n"));
  process.exit(1);
}
console.log("Security static sweep passed.");

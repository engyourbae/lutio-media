export function sanitizeSearchQuery(raw: string): string {
  let cleaned = "";

  for (let i = 0; i < raw.length; i += 1) {
    const code = raw.charCodeAt(i);
    const isWhitespaceControl =
      code === 0x09 ||
      code === 0x0a ||
      code === 0x0b ||
      code === 0x0c ||
      code === 0x0d;
    const isNonWhitespaceControl =
      (code <= 0x1f && !isWhitespaceControl) ||
      (code >= 0x7f && code <= 0x9f);

    if (!isNonWhitespaceControl) {
      cleaned += raw.charAt(i);
    }
  }

  return cleaned.replace(/\s+/g, " ").trim().slice(0, 200).trim();
}

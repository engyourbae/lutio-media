import { useEffect } from "react";
import type { EmbedSpec } from "../../types/domain";

interface SoundCloudEmbedProps {
  spec: EmbedSpec;
  onStatusChange: (status: string) => void;
}

/**
 * Renders the official SoundCloud Widget iframe preserving creator & SoundCloud attribution.
 */
export function SoundCloudEmbed({ spec, onStatusChange }: SoundCloudEmbedProps) {
  useEffect(() => {
    const onMessage = (event: MessageEvent) => {
      if (event.origin !== "https://w.soundcloud.com") return;
      if (typeof event.data !== "string") return;
      try {
        const payload = JSON.parse(event.data) as { method?: string };
        if (payload.method === "play") onStatusChange("Playing");
        if (payload.method === "pause") onStatusChange("Paused");
        if (payload.method === "finish") onStatusChange("Ended");
      } catch {
        // Ignore non-JSON messages
      }
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, [onStatusChange]);

  return (
    <div className="w-full overflow-hidden rounded-lg bg-[#141419]">
      <iframe
        src={spec.embed_url}
        title={spec.title}
        allow={spec.allow_attributes}
        style={{ minHeight: `${spec.min_height_px}px` }}
        className="w-full border-0"
      />
    </div>
  );
}

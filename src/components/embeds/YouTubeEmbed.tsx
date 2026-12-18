import { useEffect } from "react";
import type { EmbedSpec } from "../../types/domain";

interface YouTubeEmbedProps {
  spec: EmbedSpec;
  onStatusChange: (status: string) => void;
}

/**
 * Renders the official YouTube IFrame Player preserving native controls, branding, and ads.
 * Origin-checked message listener reads playerState only when exposed by the iframe API.
 */
export function YouTubeEmbed({ spec, onStatusChange }: YouTubeEmbedProps) {
  useEffect(() => {
    const allowedOrigins = new Set(["https://www.youtube.com", "https://www.youtube-nocookie.com"]);
    const onMessage = (event: MessageEvent) => {
      if (!allowedOrigins.has(event.origin)) return;
      if (typeof event.data !== "string") return;
      try {
        const parsed = JSON.parse(event.data) as {
          event?: string;
          info?: { playerState?: number };
        };
        if (parsed.event === "infoDelivery" && typeof parsed.info?.playerState === "number") {
          const map: Record<number, string> = {
            [-1]: "Unstarted",
            0: "Ended",
            1: "Playing",
            2: "Paused",
            3: "Buffering",
            5: "Video cued",
          };
          onStatusChange(map[parsed.info.playerState] ?? "Active");
        }
      } catch {
        // Ignore unrelated postMessage frames
      }
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, [onStatusChange]);

  return (
    <div className="w-full overflow-hidden rounded-lg bg-black" style={{ aspectRatio: spec.aspect_ratio }}>
      <iframe
        src={spec.embed_url}
        title={spec.title}
        allow={spec.allow_attributes}
        allowFullScreen
        referrerPolicy="strict-origin-when-cross-origin"
        className="h-full w-full border-0"
      />
    </div>
  );
}

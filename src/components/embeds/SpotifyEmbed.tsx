import type { EmbedSpec } from "../../types/domain";

/**
 * Renders the official Spotify Embed iframe obeying account eligibility and platform policies.
 */
export function SpotifyEmbed({ spec }: { spec: EmbedSpec }) {
  return (
    <div className="w-full overflow-hidden rounded-lg bg-[#121212]">
      <iframe
        src={spec.embed_url}
        title={spec.title}
        allow={spec.allow_attributes}
        loading="lazy"
        style={{ minHeight: `${spec.min_height_px}px` }}
        className="w-full border-0"
      />
    </div>
  );
}

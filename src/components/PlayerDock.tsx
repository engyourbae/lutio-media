import { ChevronDown, ChevronUp, ExternalLink, X } from "lucide-react";
import { t } from "../lib/i18n";
import { useAppState } from "../state/appState";
import { usePlayback } from "../state/playbackState";
import { usePreferences } from "../state/preferencesState";
import { SoundCloudEmbed } from "./embeds/SoundCloudEmbed";
import { SpotifyEmbed } from "./embeds/SpotifyEmbed";
import { YouTubeEmbed } from "./embeds/YouTubeEmbed";

export function PlayerDock() {
  const {
    activeItem,
    activeEmbed,
    playerExpanded,
    playerStatusText,
    setPlayerExpanded,
    setPlayerStatusText,
    closePlayer,
  } = usePlayback();
  const { preferences } = usePreferences();
  const { confirmExternal } = useAppState();

  if (!activeItem || !activeEmbed) return null;

  return (
    <section
      aria-label="Official embedded player"
      className="fixed bottom-16 left-0 right-0 z-30 border-t border-lutio-border bg-[#141419]/95 backdrop-blur-md md:bottom-0 md:left-60"
    >
      <div className="flex items-center justify-between gap-3 px-4 py-2.5">
        <div className="min-w-0 flex-1">
          <p className="truncate text-sm font-semibold text-lutio-text">{activeItem.title}</p>
          <p className="truncate text-xs text-lutio-muted">
            {activeEmbed.attribution} · {playerStatusText}
          </p>
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          <button
            type="button"
            onClick={() =>
              void confirmExternal(
                activeEmbed.external_url,
                preferences.privacy.confirm_external_navigation
              )
            }
            className="lutio-btn-ghost px-2.5 py-1.5 text-xs"
            title={t(preferences.language, "openExternal")}
          >
            <ExternalLink className="h-3.5 w-3.5" />
            <span className="hidden sm:inline">{t(preferences.language, "openExternal")}</span>
          </button>
          <button
            type="button"
            onClick={() => setPlayerExpanded(!playerExpanded)}
            aria-label={playerExpanded ? "Collapse player" : "Expand player"}
            className="lutio-btn-ghost px-2 py-1.5"
          >
            {playerExpanded ? <ChevronDown className="h-4 w-4" /> : <ChevronUp className="h-4 w-4" />}
          </button>
          <button
            type="button"
            onClick={closePlayer}
            aria-label="Close player and release resources"
            className="lutio-btn-ghost px-2 py-1.5 hover:border-rose-500/40 hover:text-rose-300"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
      </div>

      {playerExpanded && (
        <div className="max-h-[55vh] overflow-y-auto px-4 pb-4">
          <div className="mx-auto max-w-3xl space-y-2">
            {activeEmbed.provider === "youtube" && (
              <YouTubeEmbed spec={activeEmbed} onStatusChange={setPlayerStatusText} />
            )}
            {activeEmbed.provider === "spotify" && <SpotifyEmbed spec={activeEmbed} />}
            {activeEmbed.provider === "soundcloud" && (
              <SoundCloudEmbed spec={activeEmbed} onStatusChange={setPlayerStatusText} />
            )}
            {activeEmbed.notice && (
              <p className="text-[11px] text-lutio-muted">{activeEmbed.notice}</p>
            )}
          </div>
        </div>
      )}
    </section>
  );
}

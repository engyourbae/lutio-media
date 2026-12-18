import { Bookmark, BookmarkCheck, ExternalLink, FolderPlus, Play } from "lucide-react";
import { t } from "../lib/i18n";
import { providerDisplayName } from "../lib/urlResolver";
import { useAppState } from "../state/appState";
import { useLibrary } from "../state/libraryState";
import { usePlayback } from "../state/playbackState";
import { usePreferences } from "../state/preferencesState";
import type { MediaItem, ProviderId } from "../types/domain";

const PROVIDER_ACCENT: Record<ProviderId, string> = {
  youtube: "border-red-500/30 bg-red-500/10 text-red-300",
  spotify: "border-emerald-500/30 bg-emerald-500/10 text-emerald-300",
  soundcloud: "border-orange-500/30 bg-orange-500/10 text-orange-300",
};

interface MediaCardProps {
  item: MediaItem;
  onAddToCollection?: (item: MediaItem) => void;
}

export function MediaCard({ item, onAddToCollection }: MediaCardProps) {
  const { preferences } = usePreferences();
  const { openMedia } = usePlayback();
  const { isFavorited, toggleFavorite } = useLibrary();
  const { confirmExternal, notify } = useAppState();
  const saved = isFavorited(item.provider, item.id);

  const handleToggleSave = async () => {
    try {
      const nowSaved = await toggleFavorite(item);
      notify(nowSaved ? "Saved to My Library." : "Removed from My Library.", "info");
    } catch (err) {
      notify(err instanceof Error ? err.message : "Could not update library.", "error");
    }
  };

  return (
    <article className="lutio-card group flex flex-col overflow-hidden">
      <div className="relative aspect-video w-full overflow-hidden bg-[#141419]">
        {item.thumbnail_url ? (
          <img
            src={item.thumbnail_url}
            alt={item.title}
            loading="lazy"
            decoding="async"
            referrerPolicy="no-referrer"
            className="h-full w-full object-cover transition-transform duration-300 group-hover:scale-[1.02]"
          />
        ) : (
          <div className="flex h-full w-full items-center justify-center bg-gradient-to-br from-lutio-burgundy/40 to-lutio-surface text-xs uppercase tracking-widest text-lutio-muted">
            {providerDisplayName(item.provider)} · {item.content_type}
          </div>
        )}
        <span
          className={`absolute left-2.5 top-2.5 rounded-full border px-2 py-0.5 text-[11px] font-medium backdrop-blur-sm ${PROVIDER_ACCENT[item.provider]}`}
        >
          {providerDisplayName(item.provider)}
        </span>
      </div>

      <div className="flex flex-1 flex-col gap-2 p-3.5">
        <div className="space-y-1">
          <h3 className="line-clamp-2 text-sm font-semibold leading-snug text-lutio-text">
            {item.title}
          </h3>
          <p className="line-clamp-1 text-xs text-lutio-muted">{item.creator}</p>
          <p className="text-[11px] capitalize text-lutio-muted/80">
            {item.content_type} · {item.attribution}
          </p>
        </div>

        <div className="mt-auto flex flex-wrap items-center gap-1.5 pt-2">
          <button
            type="button"
            onClick={() => void openMedia(item)}
            className="lutio-btn-primary px-3 py-1.5 text-xs"
          >
            <Play className="h-3.5 w-3.5" />
            Open
          </button>

          <button
            type="button"
            onClick={() => void handleToggleSave()}
            className="lutio-btn-ghost px-2.5 py-1.5 text-xs"
            aria-label={saved ? "Remove from library" : "Save to library"}
          >
            {saved ? (
              <BookmarkCheck className="h-3.5 w-3.5 text-lutio-rose" />
            ) : (
              <Bookmark className="h-3.5 w-3.5" />
            )}
            {t(preferences.language, saved ? "savedFavorite" : "saveFavorite")}
          </button>

          {onAddToCollection && (
            <button
              type="button"
              onClick={() => onAddToCollection(item)}
              className="lutio-btn-ghost px-2 py-1.5 text-xs"
              aria-label="Add to collection"
            >
              <FolderPlus className="h-3.5 w-3.5" />
            </button>
          )}

          <button
            type="button"
            onClick={() =>
              void confirmExternal(item.external_url, preferences.privacy.confirm_external_navigation)
            }
            className="lutio-btn-ghost ml-auto px-2 py-1.5 text-xs"
            aria-label={t(preferences.language, "openExternal")}
            title={t(preferences.language, "openExternal")}
          >
            <ExternalLink className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>
    </article>
  );
}

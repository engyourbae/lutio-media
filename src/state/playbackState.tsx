import React, { createContext, useCallback, useContext, useState } from "react";
import { lutioApi } from "../lib/platform";
import type { EmbedSpec, MediaItem } from "../types/domain";
import { usePreferences } from "./preferencesState";

interface PlaybackContextValue {
  activeItem: MediaItem | null;
  activeEmbed: EmbedSpec | null;
  playerExpanded: boolean;
  playerStatusText: string;
  setPlayerExpanded: (expanded: boolean) => void;
  setPlayerStatusText: (text: string) => void;
  openMedia: (item: MediaItem) => Promise<void>;
  closePlayer: () => void;
}

const PlaybackContext = createContext<PlaybackContextValue | null>(null);

export function PlaybackProvider({ children }: { children: React.ReactNode }) {
  const { preferences } = usePreferences();
  const [activeItem, setActiveItem] = useState<MediaItem | null>(null);
  const [activeEmbed, setActiveEmbed] = useState<EmbedSpec | null>(null);
  const [playerExpanded, setPlayerExpanded] = useState(true);
  const [playerStatusText, setPlayerStatusText] = useState("Idle");

  const openMedia = useCallback(
    async (item: MediaItem) => {
      try {
        const spec = await lutioApi.createMediaEmbed(
          item,
          preferences.privacy.youtube_nocookie_mode
        );
        setActiveItem(item);
        setActiveEmbed(spec);
        setPlayerExpanded(true);
        setPlayerStatusText("Ready in official player");
      } catch {
        // Fallback to external official link for non-embeddable content (e.g. channels/artists)
        await lutioApi.openExternalUrl(item.external_url);
      }
    },
    [preferences.privacy.youtube_nocookie_mode]
  );

  // Closing unmounts the iframe completely to immediately free media decoder RAM.
  const closePlayer = useCallback(() => {
    setActiveItem(null);
    setActiveEmbed(null);
    setPlayerStatusText("Idle");
  }, []);

  return (
    <PlaybackContext.Provider
      value={{
        activeItem,
        activeEmbed,
        playerExpanded,
        playerStatusText,
        setPlayerExpanded,
        setPlayerStatusText,
        openMedia,
        closePlayer,
      }}
    >
      {children}
    </PlaybackContext.Provider>
  );
}

export function usePlayback(): PlaybackContextValue {
  const ctx = useContext(PlaybackContext);
  if (!ctx) throw new Error("usePlayback must be used inside PlaybackProvider");
  return ctx;
}

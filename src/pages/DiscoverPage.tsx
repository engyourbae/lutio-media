import { ExternalLink, Sparkles } from "lucide-react";
import { UrlResolverBar } from "../components/UrlResolverBar";
import { useAppState } from "../state/appState";
import { usePreferences } from "../state/preferencesState";

interface OfficialDestination {
  provider: string;
  label: string;
  description: string;
  url: string;
}

// Direct official navigation entry points — zero fabricated metrics or scraped feeds.
const OFFICIAL_DESTINATIONS: OfficialDestination[] = [
  {
    provider: "YouTube",
    label: "YouTube Music & Live",
    description: "Browse official live streams, premieres, and music directly on YouTube.",
    url: "https://www.youtube.com/channel/UC-9-kyTW8ZkZNDHQJ6FgpwQ",
  },
  {
    provider: "YouTube",
    label: "YouTube Podcasts",
    description: "Discover video podcasts and creator shows on YouTube.",
    url: "https://www.youtube.com/podcasts",
  },
  {
    provider: "Spotify",
    label: "Spotify Browse",
    description: "Explore moods, genres, charts, and curated playlists on Spotify.",
    url: "https://open.spotify.com/search",
  },
  {
    provider: "Spotify",
    label: "Spotify Podcasts & Shows",
    description: "Browse podcast episodes and audio shows via official Spotify Web.",
    url: "https://open.spotify.com/genre/podcasts-web",
  },
  {
    provider: "SoundCloud",
    label: "SoundCloud Discover",
    description: "Explore independent artists, mixes, and fresh uploads on SoundCloud.",
    url: "https://soundcloud.com/discover",
  },
  {
    provider: "SoundCloud",
    label: "SoundCloud Charts",
    description: "Jump straight to official SoundCloud genre charts and trending pages.",
    url: "https://soundcloud.com/charts/top",
  },
];

export function DiscoverPage() {
  const { confirmExternal } = useAppState();
  const { preferences } = usePreferences();

  return (
    <div className="space-y-6">
      <header className="space-y-2">
        <div className="flex items-center gap-2 text-lutio-rose">
          <Sparkles className="h-5 w-5" />
          <h1 className="text-xl font-bold text-lutio-text">Discover</h1>
        </div>
        <p className="max-w-2xl text-sm text-lutio-muted">
          Luti&apos;O Media never fabricates trending lists or scrapes private feeds. Jump into
          official platform discovery hubs below or paste any official HTTPS link to embed directly.
        </p>
      </header>

      <div className="lutio-card space-y-3 p-4">
        <h2 className="text-sm font-semibold text-lutio-text">Open or Embed Any Official Link</h2>
        <UrlResolverBar />
      </div>

      <section className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {OFFICIAL_DESTINATIONS.map((dest) => (
          <div key={dest.url} className="lutio-card flex flex-col gap-3 p-4">
            <span className="w-fit rounded-full border border-lutio-rose/30 bg-lutio-burgundy/30 px-2.5 py-0.5 text-[11px] font-medium text-lutio-text">
              {dest.provider}
            </span>
            <h3 className="text-sm font-semibold text-lutio-text">{dest.label}</h3>
            <p className="text-xs leading-relaxed text-lutio-muted">{dest.description}</p>
            <button
              type="button"
              onClick={() =>
                void confirmExternal(dest.url, preferences.privacy.confirm_external_navigation)
              }
              className="lutio-btn-ghost mt-auto w-fit text-xs"
            >
              <ExternalLink className="h-3.5 w-3.5" />
              Open official page
            </button>
          </div>
        ))}
      </section>
    </div>
  );
}

import { Clock, Search, Trash2 } from "lucide-react";
import { MediaCard } from "../components/MediaCard";
import { t } from "../lib/i18n";
import { useAppState } from "../state/appState";
import { useLibrary } from "../state/libraryState";
import { usePreferences } from "../state/preferencesState";
import { useSearch } from "../state/searchState";
import { fromSavedItem } from "../types/domain";

export function HistoryPage() {
  const { recentItems, searchHistory, clearHistory } = useLibrary();
  const { preferences } = usePreferences();
  const { setActiveTab, notify } = useAppState();
  const { runSearch } = useSearch();

  const handleClear = async () => {
    await clearHistory();
    notify("Activity and search history cleared.", "info");
  };

  const hasAny = recentItems.length > 0 || searchHistory.length > 0;

  return (
    <div className="space-y-6">
      <header className="flex flex-wrap items-center justify-between gap-3">
        <div className="space-y-1">
          <h1 className="text-xl font-bold text-lutio-text">{t(preferences.language, "navHistory")}</h1>
          <p className="text-sm text-lutio-muted">
            Local-only log of recently opened media embeds and past searches.
          </p>
        </div>
        {hasAny && (
          <button type="button" onClick={() => void handleClear()} className="lutio-btn-ghost text-xs">
            <Trash2 className="h-3.5 w-3.5" />
            {t(preferences.language, "clearHistory")}
          </button>
        )}
      </header>

      {!hasAny && (
        <div className="lutio-card p-8 text-center text-sm text-lutio-muted">
          {t(preferences.language, "emptyHistory")}
        </div>
      )}

      {recentItems.length > 0 && (
        <section className="space-y-3">
          <h2 className="flex items-center gap-2 text-base font-semibold text-lutio-text">
            <Clock className="h-4 w-4 text-lutio-rose" />
            Recently Opened Media
          </h2>
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
            {recentItems.map((entry) => (
              <MediaCard key={entry.entry_id} item={fromSavedItem(entry.item)} />
            ))}
          </div>
        </section>
      )}

      {searchHistory.length > 0 && (
        <section className="space-y-3">
          <h2 className="flex items-center gap-2 text-base font-semibold text-lutio-text">
            <Search className="h-4 w-4 text-lutio-rose" />
            Search History
          </h2>
          <ul className="lutio-card divide-y divide-lutio-border">
            {searchHistory.map((entry) => (
              <li key={entry.id} className="flex items-center justify-between gap-3 px-4 py-2.5 text-sm">
                <button
                  type="button"
                  onClick={() => {
                    setActiveTab("search");
                    void runSearch(entry.query);
                  }}
                  className="truncate text-left font-medium text-lutio-text hover:text-lutio-rose"
                >
                  {entry.query}
                </button>
                <span className="shrink-0 text-xs text-lutio-muted">{entry.providers_csv}</span>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}

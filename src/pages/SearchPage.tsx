import React, { useEffect, useState } from "react";
import { AlertCircle, ExternalLink, Loader2, Search, X } from "lucide-react";
import { MediaCard } from "../components/MediaCard";
import { t } from "../lib/i18n";
import { providerDisplayName } from "../lib/urlResolver";
import { useAppState } from "../state/appState";
import { useLibrary } from "../state/libraryState";
import { usePreferences } from "../state/preferencesState";
import { useSearch } from "../state/searchState";
import { ALL_PROVIDERS } from "../types/domain";

export function SearchPage() {
  const {
    query,
    setQuery,
    selectedProviders,
    toggleProvider,
    loading,
    error,
    response,
    suggestions,
    runSearch,
    refreshSuggestions,
    clearResults,
  } = useSearch();
  const { searchHistory } = useLibrary();
  const { preferences } = usePreferences();
  const { confirmExternal } = useAppState();
  const [inputFocused, setInputFocused] = useState(false);

  // Lightweight debounce for local history suggestions only (zero spam calls to remote APIs).
  useEffect(() => {
    const timer = window.setTimeout(() => {
      void refreshSuggestions(query);
    }, 180);
    return () => window.clearTimeout(timer);
  }, [query, refreshSuggestions]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    setInputFocused(false);
    void runSearch();
  };

  return (
    <div className="space-y-6">
      <header className="space-y-1">
        <h1 className="text-xl font-bold text-lutio-text">Universal Search</h1>
        <p className="text-sm text-lutio-muted">
          Searches only authorized official APIs with isolated error handling and direct external
          fallbacks whenever a service is unconfigured or unavailable.
        </p>
      </header>

      <div className="lutio-card space-y-4 p-4">
        <form onSubmit={handleSubmit} className="relative flex flex-col gap-2 sm:flex-row">
          <div className="relative flex-1">
            <Search className="pointer-events-none absolute left-3.5 top-1/2 h-4 w-4 -translate-y-1/2 text-lutio-muted" />
            <input
              type="text"
              value={query}
              onFocus={() => setInputFocused(true)}
              onBlur={() => window.setTimeout(() => setInputFocused(false), 150)}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={t(preferences.language, "searchPlaceholder")}
              className="lutio-input pl-10 pr-9"
              aria-label="Universal search query"
            />
            {query && (
              <button
                type="button"
                onClick={() => {
                  setQuery("");
                  clearResults();
                }}
                aria-label="Clear search query"
                className="absolute right-2.5 top-1/2 -translate-y-1/2 text-lutio-muted hover:text-lutio-text"
              >
                <X className="h-4 w-4" />
              </button>
            )}
            {inputFocused && suggestions.length > 0 && (
              <ul className="absolute left-0 right-0 top-full z-20 mt-1 overflow-hidden rounded-lg border border-lutio-border bg-lutio-surface shadow-subtle">
                {suggestions.map((sug) => (
                  <li key={sug}>
                    <button
                      type="button"
                      onMouseDown={() => {
                        setInputFocused(false);
                        void runSearch(sug);
                      }}
                      className="flex w-full items-center gap-2 px-3.5 py-2 text-left text-sm text-lutio-text hover:bg-lutio-surfaceAlt"
                    >
                      <Search className="h-3.5 w-3.5 text-lutio-muted" />
                      {sug}
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </div>
          <button type="submit" disabled={loading || !query.trim()} className="lutio-btn-primary shrink-0">
            {loading ? <Loader2 className="h-4 w-4 animate-spin" /> : <Search className="h-4 w-4" />}
            Search
          </button>
        </form>

        <div className="flex flex-wrap items-center gap-2">
          <span className="text-xs text-lutio-muted">Providers:</span>
          {ALL_PROVIDERS.map((p) => {
            const active = selectedProviders.includes(p);
            return (
              <button
                key={p}
                type="button"
                onClick={() => toggleProvider(p)}
                className={`rounded-full border px-3 py-1 text-xs font-medium transition-colors ${
                  active
                    ? "border-lutio-rose bg-lutio-burgundy text-lutio-text"
                    : "border-lutio-border bg-transparent text-lutio-muted hover:text-lutio-text"
                }`}
              >
                {providerDisplayName(p)}
              </button>
            );
          })}
        </div>
      </div>

      {error && (
        <div className="flex items-start gap-2.5 rounded-xl border border-rose-500/40 bg-rose-500/10 p-4 text-sm text-rose-200">
          <AlertCircle className="mt-0.5 h-4 w-4 shrink-0" />
          <span>{error}</span>
        </div>
      )}

      {loading && (
        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
          {[1, 2, 3].map((k) => (
            <div key={k} className="lutio-card animate-pulse space-y-3 p-3.5">
              <div className="aspect-video rounded-lg bg-lutio-surfaceAlt" />
              <div className="h-4 w-3/4 rounded bg-lutio-surfaceAlt" />
              <div className="h-3 w-1/2 rounded bg-lutio-surfaceAlt" />
            </div>
          ))}
        </div>
      )}

      {!loading && response && (
        <div className="space-y-6">
          <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-lutio-muted">
            <span>
              Query: <strong className="text-lutio-text">{response.normalized_query}</strong> ·{" "}
              {response.total_items} results
              {response.cache_hit ? " · served from bounded cache" : ""}
            </span>
          </div>

          {response.groups.map((group) => (
            <section key={group.provider} className="space-y-3">
              <div className="flex flex-wrap items-center justify-between gap-2 border-b border-lutio-border pb-2">
                <h2 className="text-base font-semibold text-lutio-text">
                  {group.display_name}{" "}
                  <span className="text-xs font-normal text-lutio-muted">
                    ({group.items.length}
                    {group.latency_ms > 0 ? ` · ${group.latency_ms}ms` : ""})
                  </span>
                </h2>
                <button
                  type="button"
                  onClick={() =>
                    void confirmExternal(
                      group.external_search_url,
                      preferences.privacy.confirm_external_navigation
                    )
                  }
                  className="inline-flex items-center gap-1.5 text-xs font-medium text-lutio-rose hover:underline"
                >
                  Search directly on {group.display_name}
                  <ExternalLink className="h-3.5 w-3.5" />
                </button>
              </div>

              {group.error && (
                <div className="rounded-xl border border-amber-500/30 bg-amber-500/10 px-4 py-3 text-xs text-amber-100">
                  <strong>{group.error.code}:</strong> {group.error.message}
                </div>
              )}

              {group.items.length > 0 ? (
                <>
                  <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
                    {group.items.map((item) => (
                      <MediaCard key={`${item.provider}:${item.id}`} item={item} />
                    ))}
                  </div>
                  {group.next_page_token && (
                    <button
                      type="button"
                      onClick={() => void runSearch(response.normalized_query, group.next_page_token)}
                      className="lutio-btn-ghost text-xs"
                    >
                      Load next page
                    </button>
                  )}
                </>
              ) : (
                !group.error && (
                  <p className="text-xs text-lutio-muted">
                    No matching items returned by {group.display_name}.
                  </p>
                )
              )}
            </section>
          ))}
        </div>
      )}

      {!loading && !response && searchHistory.length > 0 && (
        <section className="space-y-2.5">
          <h2 className="text-sm font-semibold text-lutio-text">Recent Searches</h2>
          <div className="flex flex-wrap gap-2">
            {searchHistory.slice(0, 12).map((entry) => (
              <button
                key={entry.id}
                type="button"
                onClick={() => void runSearch(entry.query)}
                className="lutio-btn-ghost rounded-full py-1.5 text-xs"
              >
                {entry.query}
              </button>
            ))}
          </div>
        </section>
      )}
    </div>
  );
}

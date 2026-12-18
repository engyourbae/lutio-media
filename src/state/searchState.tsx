import React, { createContext, useCallback, useContext, useRef, useState } from "react";
import { lutioApi } from "../lib/platform";
import { sanitizeSearchQuery } from "../lib/urlResolver";
import {
  ALL_PROVIDERS,
  type ProviderId,
  type UnifiedSearchResponse,
} from "../types/domain";

interface SearchContextValue {
  query: string;
  setQuery: (q: string) => void;
  selectedProviders: ProviderId[];
  toggleProvider: (p: ProviderId) => void;
  loading: boolean;
  error: string | null;
  response: UnifiedSearchResponse | null;
  suggestions: string[];
  runSearch: (overrideQuery?: string, pageToken?: string | null) => Promise<void>;
  refreshSuggestions: (prefix: string) => Promise<void>;
  clearResults: () => void;
}

const SearchContext = createContext<SearchContextValue | null>(null);

export function SearchProvider({ children }: { children: React.ReactNode }) {
  const [query, setQuery] = useState("");
  const [selectedProviders, setSelectedProviders] = useState<ProviderId[]>([...ALL_PROVIDERS]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [response, setResponse] = useState<UnifiedSearchResponse | null>(null);
  const [suggestions, setSuggestions] = useState<string[]>([]);
  // Monotonic request ID enforces stale-response cancellation without leaking old results.
  const requestIdRef = useRef(0);

  const toggleProvider = useCallback((provider: ProviderId) => {
    setSelectedProviders((prev) => {
      if (prev.includes(provider)) {
        return prev.length === 1 ? prev : prev.filter((p) => p !== provider);
      }
      return [...prev, provider];
    });
  }, []);

  const refreshSuggestions = useCallback(async (prefix: string) => {
    try {
      const items = await lutioApi.getSearchSuggestions(prefix);
      setSuggestions(items);
    } catch {
      setSuggestions([]);
    }
  }, []);

  const runSearch = useCallback(
    async (overrideQuery?: string, pageToken: string | null = null) => {
      const cleaned = sanitizeSearchQuery(overrideQuery ?? query);
      if (overrideQuery !== undefined) {
        setQuery(cleaned);
      }
      if (!cleaned) {
        setResponse(null);
        setError(null);
        return;
      }

      const myId = ++requestIdRef.current;
      setLoading(true);
      setError(null);
      try {
        const res = await lutioApi.unifiedSearch({
          query: cleaned,
          providers: selectedProviders,
          limit_per_provider: 10,
          page_token: pageToken,
        });
        if (requestIdRef.current !== myId) return;
        setResponse(res);
      } catch (err) {
        if (requestIdRef.current !== myId) return;
        setError(err instanceof Error ? err.message : "Search failed.");
      } finally {
        if (requestIdRef.current === myId) {
          setLoading(false);
        }
      }
    },
    [query, selectedProviders]
  );

  const clearResults = useCallback(() => {
    requestIdRef.current += 1;
    setResponse(null);
    setError(null);
    setLoading(false);
  }, []);

  return (
    <SearchContext.Provider
      value={{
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
      }}
    >
      {children}
    </SearchContext.Provider>
  );
}

export function useSearch(): SearchContextValue {
  const ctx = useContext(SearchContext);
  if (!ctx) throw new Error("useSearch must be used inside SearchProvider");
  return ctx;
}

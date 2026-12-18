import React, { createContext, useCallback, useContext, useEffect, useState } from "react";
import { lutioApi } from "../lib/platform";
import type {
  Collection,
  HistoryEntry,
  MediaItem,
  ProviderId,
  SavedItem,
  SearchHistoryEntry,
} from "../types/domain";

interface LibraryContextValue {
  favorites: SavedItem[];
  collections: Collection[];
  recentItems: HistoryEntry[];
  searchHistory: SearchHistoryEntry[];
  refreshAll: () => Promise<void>;
  isFavorited: (provider: ProviderId, id: string) => boolean;
  toggleFavorite: (item: MediaItem) => Promise<boolean>;
  createCollection: (name: string, description: string | null) => Promise<Collection>;
  deleteCollection: (collectionId: string) => Promise<void>;
  addItemToCollection: (collectionId: string, item: MediaItem) => Promise<void>;
  getCollectionItems: (collectionId: string) => Promise<SavedItem[]>;
  clearHistory: () => Promise<void>;
}

const LibraryContext = createContext<LibraryContextValue | null>(null);

export function LibraryProvider({ children }: { children: React.ReactNode }) {
  const [favorites, setFavorites] = useState<SavedItem[]>([]);
  const [collections, setCollections] = useState<Collection[]>([]);
  const [recentItems, setRecentItems] = useState<HistoryEntry[]>([]);
  const [searchHistory, setSearchHistory] = useState<SearchHistoryEntry[]>([]);

  const refreshAll = useCallback(async () => {
    const [favs, cols, recent, searches] = await Promise.all([
      lutioApi.listFavorites(),
      lutioApi.listCollections(),
      lutioApi.listRecentItems(60),
      lutioApi.listSearchHistory(50),
    ]);
    setFavorites(favs);
    setCollections(cols);
    setRecentItems(recent);
    setSearchHistory(searches);
  }, []);

  useEffect(() => {
    void refreshAll().catch(() => {
      // Non-fatal startup read failure
    });
  }, [refreshAll]);

  const isFavorited = useCallback(
    (provider: ProviderId, id: string) =>
      favorites.some((item) => item.provider === provider && item.id === id),
    [favorites]
  );

  const toggleFavorite = useCallback(
    async (item: MediaItem) => {
      const exists = favorites.some((f) => f.provider === item.provider && f.id === item.id);
      if (exists) {
        await lutioApi.removeFavorite(item.provider, item.id);
        setFavorites((prev) =>
          prev.filter((f) => !(f.provider === item.provider && f.id === item.id))
        );
        return false;
      }
      const saved = await lutioApi.saveFavorite(item);
      setFavorites((prev) => [saved, ...prev]);
      return true;
    },
    [favorites]
  );

  const createCollection = useCallback(async (name: string, description: string | null) => {
    const id = `col-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
    const col = await lutioApi.createCollection(id, name, description);
    setCollections((prev) => [col, ...prev]);
    return col;
  }, []);

  const deleteCollection = useCallback(async (collectionId: string) => {
    await lutioApi.deleteCollection(collectionId);
    setCollections((prev) => prev.filter((c) => c.id !== collectionId));
  }, []);

  const addItemToCollection = useCallback(
    async (collectionId: string, item: MediaItem) => {
      await lutioApi.addToCollection(collectionId, item);
      await refreshAll();
    },
    [refreshAll]
  );

  const getCollectionItems = useCallback((collectionId: string) => {
    return lutioApi.listCollectionItems(collectionId);
  }, []);

  const clearHistory = useCallback(async () => {
    await lutioApi.clearHistory();
    setRecentItems([]);
    setSearchHistory([]);
  }, []);

  return (
    <LibraryContext.Provider
      value={{
        favorites,
        collections,
        recentItems,
        searchHistory,
        refreshAll,
        isFavorited,
        toggleFavorite,
        createCollection,
        deleteCollection,
        addItemToCollection,
        getCollectionItems,
        clearHistory,
      }}
    >
      {children}
    </LibraryContext.Provider>
  );
}

export function useLibrary(): LibraryContextValue {
  const ctx = useContext(LibraryContext);
  if (!ctx) throw new Error("useLibrary must be used inside LibraryProvider");
  return ctx;
}

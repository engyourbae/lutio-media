import type {
  AppPreferences,
  Collection,
  HistoryEntry,
  ProviderConfigRecord,
  ProviderId,
  SavedItem,
  SearchHistoryEntry,
  SettingsExport,
} from "../types/domain";
import { DEFAULT_PREFERENCES } from "../types/domain";

const DB_NAME = "lutio_media_pwa";
const DB_VERSION = 1;
const MAX_HISTORY = 150;
const MAX_SEARCH_HISTORY = 80;

interface CollectionItemRow {
  key: string;
  collection_id: string;
  provider: ProviderId;
  item_id: string;
  added_at_ms: number;
}

const memoryFallback = {
  favorites: new Map<string, SavedItem>(),
  collections: new Map<string, Collection>(),
  collectionItems: new Map<string, CollectionItemRow>(),
  history: new Map<string, HistoryEntry>(),
  searchHistory: [] as SearchHistoryEntry[],
  preferences: DEFAULT_PREFERENCES,
  providerConfigs: new Map<ProviderId, ProviderConfigRecord>(),
};

let dbPromise: Promise<IDBDatabase> | null = null;

function openDb(): Promise<IDBDatabase | null> {
  if (typeof indexedDB === "undefined") {
    return Promise.resolve(null);
  }
  if (!dbPromise) {
    dbPromise = new Promise<IDBDatabase>((resolve, reject) => {
      const req = indexedDB.open(DB_NAME, DB_VERSION);
      req.onupgradeneeded = () => {
        const db = req.result;
        if (!db.objectStoreNames.contains("favorites")) {
          db.createObjectStore("favorites", { keyPath: "key" });
        }
        if (!db.objectStoreNames.contains("collections")) {
          db.createObjectStore("collections", { keyPath: "id" });
        }
        if (!db.objectStoreNames.contains("collection_items")) {
          db.createObjectStore("collection_items", { keyPath: "key" });
        }
        if (!db.objectStoreNames.contains("history")) {
          db.createObjectStore("history", { keyPath: "entry_id" });
        }
        if (!db.objectStoreNames.contains("search_history")) {
          db.createObjectStore("search_history", { keyPath: "id", autoIncrement: true });
        }
        if (!db.objectStoreNames.contains("kv")) {
          db.createObjectStore("kv", { keyPath: "key" });
        }
      };
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
  }
  return dbPromise.catch(() => null);
}

function favKey(provider: ProviderId, id: string): string {
  return `${provider}:${id}`;
}

function reqPromise<T>(req: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

export const webStorage = {
  async listFavorites(provider?: ProviderId): Promise<SavedItem[]> {
    const db = await openDb();
    let rows: SavedItem[];
    if (!db) {
      rows = Array.from(memoryFallback.favorites.values());
    } else {
      const tx = db.transaction("favorites", "readonly");
      const raw = (await reqPromise(tx.objectStore("favorites").getAll())) as Array<
        SavedItem & { key: string }
      >;
      rows = raw.map(({ key: _k, ...rest }) => rest);
    }
    return rows
      .filter((r) => !provider || r.provider === provider)
      .sort((a, b) => b.saved_at_ms - a.saved_at_ms);
  },

  async saveFavorite(item: SavedItem): Promise<SavedItem> {
    const key = favKey(item.provider, item.id);
    const db = await openDb();
    if (!db) {
      memoryFallback.favorites.set(key, item);
      return item;
    }
    const tx = db.transaction("favorites", "readwrite");
    await reqPromise(tx.objectStore("favorites").put({ ...item, key }));
    return item;
  },

  async removeFavorite(provider: ProviderId, id: string): Promise<boolean> {
    const key = favKey(provider, id);
    const db = await openDb();
    if (!db) {
      return memoryFallback.favorites.delete(key);
    }
    const tx = db.transaction(["favorites", "collection_items"], "readwrite");
    await reqPromise(tx.objectStore("favorites").delete(key));
    const allLinks = (await reqPromise(
      tx.objectStore("collection_items").getAll()
    )) as CollectionItemRow[];
    for (const link of allLinks) {
      if (link.provider === provider && link.item_id === id) {
        await reqPromise(tx.objectStore("collection_items").delete(link.key));
      }
    }
    return true;
  },

  async listCollections(): Promise<Collection[]> {
    const db = await openDb();
    let cols: Collection[];
    let links: CollectionItemRow[];
    if (!db) {
      cols = Array.from(memoryFallback.collections.values());
      links = Array.from(memoryFallback.collectionItems.values());
    } else {
      const tx = db.transaction(["collections", "collection_items"], "readonly");
      cols = (await reqPromise(tx.objectStore("collections").getAll())) as Collection[];
      links = (await reqPromise(
        tx.objectStore("collection_items").getAll()
      )) as CollectionItemRow[];
    }
    return cols
      .map((c) => ({
        ...c,
        item_count: links.filter((l) => l.collection_id === c.id).length,
      }))
      .sort((a, b) => b.updated_at_ms - a.updated_at_ms);
  },

  async createCollection(id: string, name: string, description: string | null): Promise<Collection> {
    const trimmed = name.trim();
    if (!trimmed) throw new Error("Collection name cannot be empty.");
    const now = Date.now();
    const col: Collection = {
      id,
      name: trimmed.slice(0, 80),
      description: description ? description.trim().slice(0, 240) : null,
      item_count: 0,
      created_at_ms: now,
      updated_at_ms: now,
    };
    const db = await openDb();
    if (!db) {
      memoryFallback.collections.set(id, col);
      return col;
    }
    const tx = db.transaction("collections", "readwrite");
    await reqPromise(tx.objectStore("collections").put(col));
    return col;
  },

  async addToCollection(collectionId: string, item: SavedItem): Promise<void> {
    await this.saveFavorite(item);
    const link: CollectionItemRow = {
      key: `${collectionId}:${item.provider}:${item.id}`,
      collection_id: collectionId,
      provider: item.provider,
      item_id: item.id,
      added_at_ms: Date.now(),
    };
    const db = await openDb();
    if (!db) {
      memoryFallback.collectionItems.set(link.key, link);
      const col = memoryFallback.collections.get(collectionId);
      if (col) memoryFallback.collections.set(collectionId, { ...col, updated_at_ms: Date.now() });
      return;
    }
    const tx = db.transaction(["collection_items", "collections"], "readwrite");
    await reqPromise(tx.objectStore("collection_items").put(link));
    const existing = (await reqPromise(
      tx.objectStore("collections").get(collectionId)
    )) as Collection | undefined;
    if (existing) {
      await reqPromise(
        tx.objectStore("collections").put({ ...existing, updated_at_ms: Date.now() })
      );
    }
  },

  async listCollectionItems(collectionId: string): Promise<SavedItem[]> {
    const favs = await this.listFavorites();
    const db = await openDb();
    const links: CollectionItemRow[] = !db
      ? Array.from(memoryFallback.collectionItems.values())
      : ((await reqPromise(
          db.transaction("collection_items", "readonly").objectStore("collection_items").getAll()
        )) as CollectionItemRow[]);
    const members = new Set(
      links
        .filter((l) => l.collection_id === collectionId)
        .map((l) => favKey(l.provider, l.item_id))
    );
    return favs.filter((f) => members.has(favKey(f.provider, f.id)));
  },

  async deleteCollection(collectionId: string): Promise<boolean> {
    const db = await openDb();
    if (!db) {
      const existed = memoryFallback.collections.delete(collectionId);
      for (const [k, v] of memoryFallback.collectionItems.entries()) {
        if (v.collection_id === collectionId) memoryFallback.collectionItems.delete(k);
      }
      return existed;
    }
    const tx = db.transaction(["collections", "collection_items"], "readwrite");
    await reqPromise(tx.objectStore("collections").delete(collectionId));
    const links = (await reqPromise(
      tx.objectStore("collection_items").getAll()
    )) as CollectionItemRow[];
    for (const l of links) {
      if (l.collection_id === collectionId) {
        await reqPromise(tx.objectStore("collection_items").delete(l.key));
      }
    }
    return true;
  },

  async recordRecent(item: SavedItem): Promise<void> {
    const ts = Date.now();
    const entry: HistoryEntry = {
      entry_id: `${item.provider}:${item.id}`,
      item: { ...item, saved_at_ms: ts },
      opened_at_ms: ts,
    };
    const db = await openDb();
    if (!db) {
      memoryFallback.history.set(entry.entry_id, entry);
      return;
    }
    const tx = db.transaction("history", "readwrite");
    await reqPromise(tx.objectStore("history").put(entry));
    const all = (await reqPromise(tx.objectStore("history").getAll())) as HistoryEntry[];
    if (all.length > MAX_HISTORY) {
      const sorted = all.sort((a, b) => a.opened_at_ms - b.opened_at_ms);
      for (const stale of sorted.slice(0, all.length - MAX_HISTORY)) {
        await reqPromise(tx.objectStore("history").delete(stale.entry_id));
      }
    }
  },

  async listRecent(limit: number): Promise<HistoryEntry[]> {
    const db = await openDb();
    const all = !db
      ? Array.from(memoryFallback.history.values())
      : ((await reqPromise(
          db.transaction("history", "readonly").objectStore("history").getAll()
        )) as HistoryEntry[]);
    return all.sort((a, b) => b.opened_at_ms - a.opened_at_ms).slice(0, Math.max(1, limit));
  },

  async recordSearch(query: string, providers: ProviderId[]): Promise<void> {
    const cleaned = query.trim();
    if (!cleaned) return;
    const db = await openDb();
    const entry: Omit<SearchHistoryEntry, "id"> = {
      query: cleaned,
      providers_csv: providers.join(","),
      searched_at_ms: Date.now(),
    };
    if (!db) {
      memoryFallback.searchHistory = [
        { ...entry, id: Date.now() },
        ...memoryFallback.searchHistory.filter(
          (h) => h.query.toLowerCase() !== cleaned.toLowerCase()
        ),
      ].slice(0, MAX_SEARCH_HISTORY);
      return;
    }
    const tx = db.transaction("search_history", "readwrite");
    const store = tx.objectStore("search_history");
    const existing = (await reqPromise(store.getAll())) as SearchHistoryEntry[];
    for (const row of existing) {
      if (row.query.toLowerCase() === cleaned.toLowerCase()) {
        await reqPromise(store.delete(row.id));
      }
    }
    await reqPromise(store.add(entry));
  },

  async listSearchHistory(limit: number): Promise<SearchHistoryEntry[]> {
    const db = await openDb();
    const all = !db
      ? memoryFallback.searchHistory
      : ((await reqPromise(
          db.transaction("search_history", "readonly").objectStore("search_history").getAll()
        )) as SearchHistoryEntry[]);
    return all.sort((a, b) => b.searched_at_ms - a.searched_at_ms).slice(0, Math.max(1, limit));
  },

  async clearHistory(): Promise<void> {
    const db = await openDb();
    if (!db) {
      memoryFallback.history.clear();
      memoryFallback.searchHistory = [];
      return;
    }
    const tx = db.transaction(["history", "search_history"], "readwrite");
    await reqPromise(tx.objectStore("history").clear());
    await reqPromise(tx.objectStore("search_history").clear());
  },

  async loadPreferences(): Promise<AppPreferences> {
    const db = await openDb();
    if (!db) return memoryFallback.preferences;
    const row = (await reqPromise(
      db.transaction("kv", "readonly").objectStore("kv").get("preferences")
    )) as { key: string; value: AppPreferences } | undefined;
    return row ? { ...DEFAULT_PREFERENCES, ...row.value } : DEFAULT_PREFERENCES;
  },

  async savePreferences(prefs: AppPreferences): Promise<AppPreferences> {
    const clamped: AppPreferences = {
      ...prefs,
      max_cache_entries: Math.min(500, Math.max(20, prefs.max_cache_entries)),
    };
    const db = await openDb();
    if (!db) {
      memoryFallback.preferences = clamped;
      return clamped;
    }
    await reqPromise(
      db.transaction("kv", "readwrite").objectStore("kv").put({ key: "preferences", value: clamped })
    );
    return clamped;
  },

  async exportSettings(): Promise<SettingsExport> {
    const preferences = await this.loadPreferences();
    return {
      schema_version: 1,
      exported_at_ms: Date.now(),
      preferences,
      provider_configs: Array.from(memoryFallback.providerConfigs.values()),
    };
  },

  async importSettings(rawJson: string): Promise<AppPreferences> {
    if (rawJson.length > 512 * 1024) {
      throw new Error("Settings JSON exceeds 512 KB limit.");
    }
    const parsed = JSON.parse(rawJson) as Partial<SettingsExport>;
    if (parsed.schema_version !== 1 || !parsed.preferences) {
      throw new Error("Invalid or unsupported settings schema version.");
    }
    return this.savePreferences({ ...DEFAULT_PREFERENCES, ...parsed.preferences });
  },
};

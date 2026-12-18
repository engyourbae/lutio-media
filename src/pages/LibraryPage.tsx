import React, { useState } from "react";
import { FolderPlus, Trash2 } from "lucide-react";
import { MediaCard } from "../components/MediaCard";
import { t } from "../lib/i18n";
import { providerDisplayName } from "../lib/urlResolver";
import { useAppState } from "../state/appState";
import { useLibrary } from "../state/libraryState";
import { usePreferences } from "../state/preferencesState";
import {
  ALL_PROVIDERS,
  fromSavedItem,
  type MediaItem,
  type ProviderId,
  type SavedItem,
} from "../types/domain";

export function LibraryPage() {
  const { favorites, collections, createCollection, deleteCollection, addItemToCollection, getCollectionItems } =
    useLibrary();
  const { preferences } = usePreferences();
  const { notify } = useAppState();

  const [providerFilter, setProviderFilter] = useState<ProviderId | "all">("all");
  const [newColName, setNewColName] = useState("");
  const [activeCollectionId, setActiveCollectionId] = useState<string | null>(null);
  const [collectionItems, setCollectionItems] = useState<SavedItem[]>([]);
  const [assigningItem, setAssigningItem] = useState<MediaItem | null>(null);

  const visibleFavorites =
    providerFilter === "all"
      ? favorites
      : favorites.filter((f) => f.provider === providerFilter);

  const handleCreateCollection = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newColName.trim()) return;
    try {
      await createCollection(newColName, null);
      setNewColName("");
      notify("Collection created.", "success");
    } catch (err) {
      notify(err instanceof Error ? err.message : "Could not create collection.", "error");
    }
  };

  const handleOpenCollection = async (id: string) => {
    if (activeCollectionId === id) {
      setActiveCollectionId(null);
      setCollectionItems([]);
      return;
    }
    const items = await getCollectionItems(id);
    setActiveCollectionId(id);
    setCollectionItems(items);
  };

  const handleAssign = async (collectionId: string) => {
    if (!assigningItem) return;
    try {
      await addItemToCollection(collectionId, assigningItem);
      notify("Added to collection.", "success");
      setAssigningItem(null);
      if (activeCollectionId === collectionId) {
        setCollectionItems(await getCollectionItems(collectionId));
      }
    } catch (err) {
      notify(err instanceof Error ? err.message : "Could not add item.", "error");
    }
  };

  return (
    <div className="space-y-6">
      <header className="space-y-1">
        <h1 className="text-xl font-bold text-lutio-text">{t(preferences.language, "navLibrary")}</h1>
        <p className="text-sm text-lutio-muted">
          Saved favorites and custom playlists stored locally (SQLite on Desktop, IndexedDB on PWA).
        </p>
      </header>

      <section className="lutio-card space-y-3 p-4">
        <h2 className="text-sm font-semibold text-lutio-text">Collections ({collections.length})</h2>
        <form onSubmit={(e) => void handleCreateCollection(e)} className="flex flex-col gap-2 sm:flex-row">
          <input
            type="text"
            value={newColName}
            onChange={(e) => setNewColName(e.target.value)}
            placeholder="New collection name..."
            className="lutio-input"
            maxLength={80}
          />
          <button type="submit" disabled={!newColName.trim()} className="lutio-btn-primary shrink-0">
            <FolderPlus className="h-4 w-4" />
            Create
          </button>
        </form>

        {collections.length > 0 && (
          <div className="flex flex-wrap gap-2">
            {collections.map((col) => (
              <div
                key={col.id}
                className={`flex items-center gap-2 rounded-lg border px-3 py-1.5 text-xs ${
                  activeCollectionId === col.id
                    ? "border-lutio-rose bg-lutio-burgundy/40 text-lutio-text"
                    : "border-lutio-border bg-[#141419] text-lutio-text"
                }`}
              >
                <button
                  type="button"
                  onClick={() => void handleOpenCollection(col.id)}
                  className="font-medium hover:underline"
                >
                  {col.name} ({col.item_count})
                </button>
                <button
                  type="button"
                  onClick={() => void deleteCollection(col.id)}
                  aria-label={`Delete collection ${col.name}`}
                  className="text-lutio-muted hover:text-rose-400"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            ))}
          </div>
        )}

        {activeCollectionId && (
          <div className="space-y-3 border-t border-lutio-border pt-3">
            <p className="text-xs font-medium text-lutio-muted">Collection items</p>
            {collectionItems.length === 0 ? (
              <p className="text-xs text-lutio-muted">No items inside this collection yet.</p>
            ) : (
              <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
                {collectionItems.map((item) => (
                  <MediaCard key={`${item.provider}:${item.id}`} item={fromSavedItem(item)} />
                ))}
              </div>
            )}
          </div>
        )}
      </section>

      {assigningItem && (
        <div className="lutio-card space-y-2 border-lutio-rose/50 p-4">
          <div className="flex items-center justify-between">
            <p className="text-sm font-medium text-lutio-text">
              Add &ldquo;{assigningItem.title}&rdquo; to collection:
            </p>
            <button
              type="button"
              onClick={() => setAssigningItem(null)}
              className="text-xs text-lutio-muted hover:text-lutio-text"
            >
              Cancel
            </button>
          </div>
          {collections.length === 0 ? (
            <p className="text-xs text-lutio-muted">Create a collection above first.</p>
          ) : (
            <div className="flex flex-wrap gap-2">
              {collections.map((c) => (
                <button
                  key={c.id}
                  type="button"
                  onClick={() => void handleAssign(c.id)}
                  className="lutio-btn-ghost py-1.5 text-xs"
                >
                  {c.name}
                </button>
              ))}
            </div>
          )}
        </div>
      )}

      <section className="space-y-3">
        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={() => setProviderFilter("all")}
            className={`rounded-full border px-3 py-1 text-xs font-medium ${
              providerFilter === "all"
                ? "border-lutio-rose bg-lutio-burgundy text-lutio-text"
                : "border-lutio-border text-lutio-muted"
            }`}
          >
            All ({favorites.length})
          </button>
          {ALL_PROVIDERS.map((p) => (
            <button
              key={p}
              type="button"
              onClick={() => setProviderFilter(p)}
              className={`rounded-full border px-3 py-1 text-xs font-medium ${
                providerFilter === p
                  ? "border-lutio-rose bg-lutio-burgundy text-lutio-text"
                  : "border-lutio-border text-lutio-muted"
              }`}
            >
              {providerDisplayName(p)} ({favorites.filter((f) => f.provider === p).length})
            </button>
          ))}
        </div>

        {visibleFavorites.length === 0 ? (
          <p className="lutio-card p-8 text-center text-sm text-lutio-muted">
            {t(preferences.language, "emptyLibrary")}
          </p>
        ) : (
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
            {visibleFavorites.map((item) => (
              <MediaCard
                key={`${item.provider}:${item.id}`}
                item={fromSavedItem(item)}
                onAddToCollection={(m) => setAssigningItem(m)}
              />
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

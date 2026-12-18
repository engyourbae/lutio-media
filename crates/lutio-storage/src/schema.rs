/// Versioned SQLite DDL statements executed idempotently on open.
/// Strictly stores metadata and user preferences — never copyrighted media blobs or passwords.
pub const SCHEMA_V1: &str = r#"
CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS favorites (
    provider TEXT NOT NULL,
    id TEXT NOT NULL,
    content_type TEXT NOT NULL,
    title TEXT NOT NULL,
    creator TEXT NOT NULL,
    creator_url TEXT,
    thumbnail_url TEXT,
    external_url TEXT NOT NULL,
    embed_url TEXT,
    attribution TEXT NOT NULL,
    saved_at_ms INTEGER NOT NULL,
    PRIMARY KEY (provider, id)
);
CREATE INDEX IF NOT EXISTS idx_favorites_saved_at ON favorites (saved_at_ms DESC);
CREATE INDEX IF NOT EXISTS idx_favorites_provider ON favorites (provider, content_type);

CREATE TABLE IF NOT EXISTS collections (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    description TEXT,
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_collections_updated ON collections (updated_at_ms DESC);

CREATE TABLE IF NOT EXISTS collection_items (
    collection_id TEXT NOT NULL,
    provider TEXT NOT NULL,
    item_id TEXT NOT NULL,
    added_at_ms INTEGER NOT NULL,
    PRIMARY KEY (collection_id, provider, item_id),
    FOREIGN KEY (collection_id) REFERENCES collections(id) ON DELETE CASCADE,
    FOREIGN KEY (provider, item_id) REFERENCES favorites(provider, id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_collection_items_added ON collection_items (collection_id, added_at_ms DESC);

CREATE TABLE IF NOT EXISTS recent_items (
    entry_id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    item_id TEXT NOT NULL,
    content_type TEXT NOT NULL,
    title TEXT NOT NULL,
    creator TEXT NOT NULL,
    creator_url TEXT,
    thumbnail_url TEXT,
    external_url TEXT NOT NULL,
    embed_url TEXT,
    attribution TEXT NOT NULL,
    opened_at_ms INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_recent_items_opened ON recent_items (opened_at_ms DESC);
CREATE INDEX IF NOT EXISTS idx_recent_items_provider_id ON recent_items (provider, item_id);

CREATE TABLE IF NOT EXISTS search_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    query TEXT NOT NULL,
    providers_csv TEXT NOT NULL,
    searched_at_ms INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_search_history_time ON search_history (searched_at_ms DESC);
CREATE INDEX IF NOT EXISTS idx_search_history_query ON search_history (query);

CREATE TABLE IF NOT EXISTS preferences (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS provider_configs (
    provider TEXT PRIMARY KEY,
    enabled INTEGER NOT NULL DEFAULT 1,
    public_client_id TEXT,
    privacy_mode INTEGER NOT NULL DEFAULT 1,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS response_cache (
    cache_key TEXT PRIMARY KEY,
    payload_json TEXT NOT NULL,
    expires_at_ms INTEGER NOT NULL,
    created_at_ms INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_response_cache_expires ON response_cache (expires_at_ms ASC);
"#;

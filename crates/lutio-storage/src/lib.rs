pub mod schema;

use lutio_core::{
    AppPreferences, Collection, ContentType, HistoryEntry, LutioError, LutioResult,
    ProviderConfigRecord, ProviderId, SavedItem, SearchHistoryEntry, SettingsExport,
    SETTINGS_SCHEMA_VERSION,
};
use lutio_security::{sanitize_search_query, validate_collection_name};
use serde::{Deserialize, Serialize};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::{Row, SqlitePool};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const PREFERENCES_KEY: &str = "app_preferences";
const MAX_IMPORT_BYTES: usize = 512 * 1024;
const MAX_RECENT_ITEMS: i64 = 200;
const MAX_SEARCH_HISTORY: i64 = 100;

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryInfo {
    pub recovered: bool,
    pub backup_path: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Storage {
    pool: SqlitePool,
}

impl Storage {
    /// Opens an existing SQLite DB or creates it with WAL mode, foreign keys, and indexes.
    pub async fn open(db_path: &Path) -> LutioResult<Self> {
        if let Some(parent) = db_path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    LutioError::Storage(format!("Failed creating DB directory: {e}"))
                })?;
            }
        }
        let options = SqliteConnectOptions::new()
            .filename(db_path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));

        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .connect_with(options)
            .await
            .map_err(|e| LutioError::Storage(format!("SQLite open failed: {e}")))?;

        let storage = Self { pool };
        storage.verify_integrity().await?;
        storage.migrate().await?;
        Ok(storage)
    }

    /// Opens an ephemeral in-memory SQLite database for automated tests.
    pub async fn open_in_memory() -> LutioResult<Self> {
        let options = SqliteConnectOptions::new()
            .filename(":memory:")
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .map_err(|e| LutioError::Storage(format!("SQLite in-memory open failed: {e}")))?;
        let storage = Self { pool };
        storage.migrate().await?;
        Ok(storage)
    }

    /// Attempts to open the database; if corruption is detected, safely quarantines the corrupt
    /// file as `<name>.corrupt.<timestamp>` and initializes a fresh database.
    pub async fn open_or_recover(db_path: &Path) -> LutioResult<(Self, RecoveryInfo)> {
        match Self::open(db_path).await {
            Ok(storage) => Ok((
                storage,
                RecoveryInfo {
                    recovered: false,
                    backup_path: None,
                    reason: None,
                },
            )),
            Err(err) => {
                tracing::warn!(error = %err, path = %db_path.display(), "Database open/integrity failed; attempting safe recovery");
                let backup_path = quarantine_corrupt_files(db_path)?;
                let fresh = Self::open(db_path).await?;
                Ok((
                    fresh,
                    RecoveryInfo {
                        recovered: true,
                        backup_path: Some(backup_path.display().to_string()),
                        reason: Some(err.to_string()),
                    },
                ))
            }
        }
    }

    pub async fn verify_integrity(&self) -> LutioResult<()> {
        let row = sqlx::query("PRAGMA integrity_check;")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| LutioError::Storage(format!("Integrity check query failed: {e}")))?;
        let result: String = row
            .try_get(0)
            .map_err(|e| LutioError::Storage(format!("Integrity check decode failed: {e}")))?;
        if result.trim().eq_ignore_ascii_case("ok") {
            Ok(())
        } else {
            Err(LutioError::Storage(format!(
                "SQLite integrity check reported: {result}"
            )))
        }
    }

    async fn migrate(&self) -> LutioResult<()> {
        for stmt in schema::SCHEMA_V1.split(';') {
            let trimmed = stmt.trim();
            if trimmed.is_empty() {
                continue;
            }
            sqlx::query(trimmed)
                .execute(&self.pool)
                .await
                .map_err(|e| LutioError::Storage(format!("Migration statement failed: {e}")))?;
        }
        sqlx::query(
            "INSERT OR IGNORE INTO schema_migrations (version, applied_at_ms) VALUES (1, ?)",
        )
        .bind(now_ms())
        .execute(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("Migration version record failed: {e}")))?;
        Ok(())
    }

    pub async fn close(&self) {
        self.pool.close().await;
    }

    pub async fn save_favorite(&self, item: &SavedItem) -> LutioResult<()> {
        sqlx::query(
            r#"
            INSERT INTO favorites (
                provider, id, content_type, title, creator, creator_url,
                thumbnail_url, external_url, embed_url, attribution, saved_at_ms
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(provider, id) DO UPDATE SET
                title = excluded.title,
                creator = excluded.creator,
                creator_url = excluded.creator_url,
                thumbnail_url = excluded.thumbnail_url,
                external_url = excluded.external_url,
                embed_url = excluded.embed_url,
                attribution = excluded.attribution,
                saved_at_ms = excluded.saved_at_ms
            "#,
        )
        .bind(item.provider.as_str())
        .bind(&item.id)
        .bind(item.content_type.to_string())
        .bind(&item.title)
        .bind(&item.creator)
        .bind(&item.creator_url)
        .bind(&item.thumbnail_url)
        .bind(&item.external_url)
        .bind(&item.embed_url)
        .bind(&item.attribution)
        .bind(item.saved_at_ms)
        .execute(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("save_favorite failed: {e}")))?;
        Ok(())
    }

    pub async fn list_favorites(
        &self,
        provider: Option<ProviderId>,
    ) -> LutioResult<Vec<SavedItem>> {
        let rows = match provider {
            Some(p) => {
                sqlx::query(
                    "SELECT provider, id, content_type, title, creator, creator_url, thumbnail_url, external_url, embed_url, attribution, saved_at_ms                      FROM favorites WHERE provider = ? ORDER BY saved_at_ms DESC",
                )
                .bind(p.as_str())
                .fetch_all(&self.pool)
                .await
            }
            None => {
                sqlx::query(
                    "SELECT provider, id, content_type, title, creator, creator_url, thumbnail_url, external_url, embed_url, attribution, saved_at_ms                      FROM favorites ORDER BY saved_at_ms DESC",
                )
                .fetch_all(&self.pool)
                .await
            }
        }
        .map_err(|e| LutioError::Storage(format!("list_favorites failed: {e}")))?;

        let mut items = Vec::with_capacity(rows.len());
        for row in rows {
            items.push(row_to_saved_item(&row)?);
        }
        Ok(items)
    }

    pub async fn remove_favorite(&self, provider: ProviderId, id: &str) -> LutioResult<bool> {
        let res = sqlx::query("DELETE FROM favorites WHERE provider = ? AND id = ?")
            .bind(provider.as_str())
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| LutioError::Storage(format!("remove_favorite failed: {e}")))?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn create_collection(
        &self,
        id: &str,
        raw_name: &str,
        description: Option<&str>,
    ) -> LutioResult<Collection> {
        let name = validate_collection_name(raw_name)?;
        let ts = now_ms();
        let desc = description.map(|d| d.trim().chars().take(240).collect::<String>());
        sqlx::query(
            "INSERT INTO collections (id, name, description, created_at_ms, updated_at_ms) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(&name)
        .bind(&desc)
        .bind(ts)
        .bind(ts)
        .execute(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("create_collection failed: {e}")))?;

        Ok(Collection {
            id: id.to_string(),
            name,
            description: desc,
            item_count: 0,
            created_at_ms: ts,
            updated_at_ms: ts,
        })
    }

    pub async fn list_collections(&self) -> LutioResult<Vec<Collection>> {
        let rows = sqlx::query(
            r#"
            SELECT c.id, c.name, c.description, c.created_at_ms, c.updated_at_ms,
                   COUNT(ci.item_id) AS item_count
            FROM collections c
            LEFT JOIN collection_items ci ON ci.collection_id = c.id
            GROUP BY c.id
            ORDER BY c.updated_at_ms DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("list_collections failed: {e}")))?;

        let mut list = Vec::with_capacity(rows.len());
        for row in rows {
            list.push(Collection {
                id: row.try_get("id").map_err(map_row_err)?,
                name: row.try_get("name").map_err(map_row_err)?,
                description: row.try_get("description").map_err(map_row_err)?,
                item_count: row
                    .try_get::<i64, _>("item_count")
                    .map_err(map_row_err)?
                    .max(0) as u64,
                created_at_ms: row.try_get("created_at_ms").map_err(map_row_err)?,
                updated_at_ms: row.try_get("updated_at_ms").map_err(map_row_err)?,
            });
        }
        Ok(list)
    }

    pub async fn list_collection_items(&self, collection_id: &str) -> LutioResult<Vec<SavedItem>> {
        let rows = sqlx::query(
            r#"
            SELECT f.provider, f.id, f.content_type, f.title, f.creator, f.creator_url,
                   f.thumbnail_url, f.external_url, f.embed_url, f.attribution, f.saved_at_ms
            FROM collection_items ci
            INNER JOIN favorites f ON f.provider = ci.provider AND f.id = ci.item_id
            WHERE ci.collection_id = ?
            ORDER BY ci.added_at_ms DESC
            "#,
        )
        .bind(collection_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("list_collection_items failed: {e}")))?;

        let mut list = Vec::with_capacity(rows.len());
        for row in rows {
            list.push(row_to_saved_item(&row)?);
        }
        Ok(list)
    }

    pub async fn add_item_to_collection(
        &self,
        collection_id: &str,
        item: &SavedItem,
    ) -> LutioResult<()> {
        self.save_favorite(item).await?;
        let ts = now_ms();
        sqlx::query(
            "INSERT OR IGNORE INTO collection_items (collection_id, provider, item_id, added_at_ms) VALUES (?, ?, ?, ?)",
        )
        .bind(collection_id)
        .bind(item.provider.as_str())
        .bind(&item.id)
        .bind(ts)
        .execute(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("add_item_to_collection failed: {e}")))?;

        sqlx::query("UPDATE collections SET updated_at_ms = ? WHERE id = ?")
            .bind(ts)
            .bind(collection_id)
            .execute(&self.pool)
            .await
            .map_err(|e| LutioError::Storage(format!("collection touch failed: {e}")))?;
        Ok(())
    }

    pub async fn delete_collection(&self, collection_id: &str) -> LutioResult<bool> {
        let res = sqlx::query("DELETE FROM collections WHERE id = ?")
            .bind(collection_id)
            .execute(&self.pool)
            .await
            .map_err(|e| LutioError::Storage(format!("delete_collection failed: {e}")))?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn record_recent_item(&self, item: &SavedItem) -> LutioResult<()> {
        let ts = now_ms();
        let entry_id = format!("{}:{}:{}", item.provider.as_str(), item.id, ts);
        sqlx::query("DELETE FROM recent_items WHERE provider = ? AND item_id = ?")
            .bind(item.provider.as_str())
            .bind(&item.id)
            .execute(&self.pool)
            .await
            .map_err(|e| LutioError::Storage(format!("dedup recent_items failed: {e}")))?;

        sqlx::query(
            r#"
            INSERT INTO recent_items (
                entry_id, provider, item_id, content_type, title, creator,
                creator_url, thumbnail_url, external_url, embed_url, attribution, opened_at_ms
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&entry_id)
        .bind(item.provider.as_str())
        .bind(&item.id)
        .bind(item.content_type.to_string())
        .bind(&item.title)
        .bind(&item.creator)
        .bind(&item.creator_url)
        .bind(&item.thumbnail_url)
        .bind(&item.external_url)
        .bind(&item.embed_url)
        .bind(&item.attribution)
        .bind(ts)
        .execute(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("record_recent_item failed: {e}")))?;

        sqlx::query(
            "DELETE FROM recent_items WHERE entry_id NOT IN (SELECT entry_id FROM recent_items ORDER BY opened_at_ms DESC LIMIT ?)",
        )
        .bind(MAX_RECENT_ITEMS)
        .execute(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("trim recent_items failed: {e}")))?;
        Ok(())
    }

    pub async fn list_recent_items(&self, limit: u32) -> LutioResult<Vec<HistoryEntry>> {
        let clamped = limit.clamp(1, 200) as i64;
        let rows = sqlx::query(
            "SELECT entry_id, provider, item_id AS id, content_type, title, creator, creator_url,              thumbnail_url, external_url, embed_url, attribution, opened_at_ms              FROM recent_items ORDER BY opened_at_ms DESC LIMIT ?",
        )
        .bind(clamped)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("list_recent_items failed: {e}")))?;

        let mut list = Vec::with_capacity(rows.len());
        for row in rows {
            let opened_at_ms: i64 = row.try_get("opened_at_ms").map_err(map_row_err)?;
            let item = row_to_saved_item_with_saved_at(&row, opened_at_ms)?;
            let entry_id: String = row.try_get("entry_id").map_err(map_row_err)?;
            list.push(HistoryEntry {
                entry_id,
                item,
                opened_at_ms,
            });
        }
        Ok(list)
    }

    pub async fn clear_history(&self) -> LutioResult<()> {
        sqlx::query("DELETE FROM recent_items")
            .execute(&self.pool)
            .await
            .map_err(|e| LutioError::Storage(format!("clear recent_items failed: {e}")))?;
        sqlx::query("DELETE FROM search_history")
            .execute(&self.pool)
            .await
            .map_err(|e| LutioError::Storage(format!("clear search_history failed: {e}")))?;
        Ok(())
    }

    pub async fn record_search_query(
        &self,
        raw_query: &str,
        providers: &[ProviderId],
    ) -> LutioResult<()> {
        let cleaned = sanitize_search_query(raw_query);
        if cleaned.is_empty() {
            return Ok(());
        }
        let csv = providers
            .iter()
            .map(|p| p.as_str())
            .collect::<Vec<&str>>()
            .join(",");
        sqlx::query("DELETE FROM search_history WHERE lower(query) = lower(?)")
            .bind(&cleaned)
            .execute(&self.pool)
            .await
            .map_err(|e| LutioError::Storage(format!("dedup search_history failed: {e}")))?;

        sqlx::query(
            "INSERT INTO search_history (query, providers_csv, searched_at_ms) VALUES (?, ?, ?)",
        )
        .bind(&cleaned)
        .bind(&csv)
        .bind(now_ms())
        .execute(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("insert search_history failed: {e}")))?;

        sqlx::query(
            "DELETE FROM search_history WHERE id NOT IN (SELECT id FROM search_history ORDER BY searched_at_ms DESC LIMIT ?)",
        )
        .bind(MAX_SEARCH_HISTORY)
        .execute(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("trim search_history failed: {e}")))?;
        Ok(())
    }

    pub async fn list_search_history(&self, limit: u32) -> LutioResult<Vec<SearchHistoryEntry>> {
        let clamped = limit.clamp(1, 100) as i64;
        let rows = sqlx::query(
            "SELECT id, query, providers_csv, searched_at_ms FROM search_history ORDER BY searched_at_ms DESC LIMIT ?",
        )
        .bind(clamped)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("list_search_history failed: {e}")))?;

        let mut list = Vec::with_capacity(rows.len());
        for row in rows {
            list.push(SearchHistoryEntry {
                id: row.try_get("id").map_err(map_row_err)?,
                query: row.try_get("query").map_err(map_row_err)?,
                providers_csv: row.try_get("providers_csv").map_err(map_row_err)?,
                searched_at_ms: row.try_get("searched_at_ms").map_err(map_row_err)?,
            });
        }
        Ok(list)
    }

    pub async fn load_preferences(&self) -> LutioResult<AppPreferences> {
        let row = sqlx::query("SELECT value_json FROM preferences WHERE key = ?")
            .bind(PREFERENCES_KEY)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| LutioError::Storage(format!("load_preferences failed: {e}")))?;
        match row {
            Some(r) => {
                let raw: String = r.try_get("value_json").map_err(map_row_err)?;
                let parsed: AppPreferences = serde_json::from_str(&raw).map_err(|e| {
                    LutioError::Serialization(format!("Invalid preferences JSON: {e}"))
                })?;
                Ok(parsed.clamped())
            }
            None => Ok(AppPreferences::default()),
        }
    }

    pub async fn save_preferences(&self, prefs: &AppPreferences) -> LutioResult<AppPreferences> {
        let safe = prefs.clone().clamped();
        let json = serde_json::to_string(&safe)
            .map_err(|e| LutioError::Serialization(format!("Preferences encode failed: {e}")))?;
        sqlx::query(
            "INSERT INTO preferences (key, value_json, updated_at_ms) VALUES (?, ?, ?)              ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at_ms = excluded.updated_at_ms",
        )
        .bind(PREFERENCES_KEY)
        .bind(&json)
        .bind(now_ms())
        .execute(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("save_preferences failed: {e}")))?;
        Ok(safe)
    }

    pub async fn save_provider_config(&self, cfg: &ProviderConfigRecord) -> LutioResult<()> {
        sqlx::query(
            "INSERT INTO provider_configs (provider, enabled, public_client_id, privacy_mode, updated_at_ms)              VALUES (?, ?, ?, ?, ?)              ON CONFLICT(provider) DO UPDATE SET enabled = excluded.enabled, public_client_id = excluded.public_client_id, privacy_mode = excluded.privacy_mode, updated_at_ms = excluded.updated_at_ms",
        )
        .bind(cfg.provider.as_str())
        .bind(if cfg.enabled { 1i64 } else { 0i64 })
        .bind(&cfg.public_client_id)
        .bind(if cfg.privacy_mode { 1i64 } else { 0i64 })
        .bind(cfg.updated_at_ms)
        .execute(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("save_provider_config failed: {e}")))?;
        Ok(())
    }

    pub async fn list_provider_configs(&self) -> LutioResult<Vec<ProviderConfigRecord>> {
        let rows = sqlx::query(
            "SELECT provider, enabled, public_client_id, privacy_mode, updated_at_ms FROM provider_configs",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("list_provider_configs failed: {e}")))?;

        let mut list = Vec::with_capacity(rows.len());
        for row in rows {
            let p_str: String = row.try_get("provider").map_err(map_row_err)?;
            let provider = ProviderId::from_str(&p_str).map_err(LutioError::Storage)?;
            let enabled: i64 = row.try_get("enabled").map_err(map_row_err)?;
            let privacy_mode: i64 = row.try_get("privacy_mode").map_err(map_row_err)?;
            list.push(ProviderConfigRecord {
                provider,
                enabled: enabled != 0,
                public_client_id: row.try_get("public_client_id").map_err(map_row_err)?,
                privacy_mode: privacy_mode != 0,
                updated_at_ms: row.try_get("updated_at_ms").map_err(map_row_err)?,
            });
        }
        Ok(list)
    }

    pub async fn export_settings(&self) -> LutioResult<SettingsExport> {
        let preferences = self.load_preferences().await?;
        let provider_configs = self.list_provider_configs().await?;
        Ok(SettingsExport {
            schema_version: SETTINGS_SCHEMA_VERSION,
            exported_at_ms: now_ms(),
            preferences,
            provider_configs,
        })
    }

    pub async fn import_settings_json(&self, raw_json: &str) -> LutioResult<AppPreferences> {
        if raw_json.len() > MAX_IMPORT_BYTES {
            return Err(LutioError::InvalidInput(
                "Settings payload exceeds 512 KB limit".to_string(),
            ));
        }
        let parsed: SettingsExport = serde_json::from_str(raw_json)
            .map_err(|e| LutioError::InvalidInput(format!("Invalid settings export JSON: {e}")))?;
        if parsed.schema_version != SETTINGS_SCHEMA_VERSION {
            return Err(LutioError::InvalidInput(format!(
                "Unsupported settings schema version: {}",
                parsed.schema_version
            )));
        }
        let saved_prefs = self.save_preferences(&parsed.preferences).await?;
        for cfg in &parsed.provider_configs {
            self.save_provider_config(cfg).await?;
        }
        Ok(saved_prefs)
    }

    pub async fn cache_put(
        &self,
        key: &str,
        payload_json: &str,
        ttl_ms: i64,
        max_entries: u32,
    ) -> LutioResult<()> {
        let ts = now_ms();
        let expires = ts.saturating_add(ttl_ms.max(1_000));
        sqlx::query(
            "INSERT INTO response_cache (cache_key, payload_json, expires_at_ms, created_at_ms)              VALUES (?, ?, ?, ?)              ON CONFLICT(cache_key) DO UPDATE SET payload_json = excluded.payload_json, expires_at_ms = excluded.expires_at_ms, created_at_ms = excluded.created_at_ms",
        )
        .bind(key)
        .bind(payload_json)
        .bind(expires)
        .bind(ts)
        .execute(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("cache_put failed: {e}")))?;

        sqlx::query("DELETE FROM response_cache WHERE expires_at_ms <= ?")
            .bind(ts)
            .execute(&self.pool)
            .await
            .map_err(|e| LutioError::Storage(format!("cache expire prune failed: {e}")))?;

        let cap = max_entries.clamp(20, 500) as i64;
        sqlx::query(
            "DELETE FROM response_cache WHERE cache_key NOT IN (SELECT cache_key FROM response_cache ORDER BY created_at_ms DESC LIMIT ?)",
        )
        .bind(cap)
        .execute(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("cache cap prune failed: {e}")))?;
        Ok(())
    }

    pub async fn cache_get(&self, key: &str) -> LutioResult<Option<String>> {
        let ts = now_ms();
        let row = sqlx::query(
            "SELECT payload_json FROM response_cache WHERE cache_key = ? AND expires_at_ms > ?",
        )
        .bind(key)
        .bind(ts)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| LutioError::Storage(format!("cache_get failed: {e}")))?;
        match row {
            Some(r) => Ok(Some(r.try_get("payload_json").map_err(map_row_err)?)),
            None => Ok(None),
        }
    }

    pub async fn clear_cache(&self) -> LutioResult<u64> {
        let res = sqlx::query("DELETE FROM response_cache")
            .execute(&self.pool)
            .await
            .map_err(|e| LutioError::Storage(format!("clear_cache failed: {e}")))?;
        Ok(res.rows_affected())
    }
}

fn map_row_err(e: sqlx::Error) -> LutioError {
    LutioError::Storage(format!("Row decode failed: {e}"))
}

fn parse_content_type(raw: &str) -> ContentType {
    match raw {
        "video" => ContentType::Video,
        "track" => ContentType::Track,
        "album" => ContentType::Album,
        "playlist" => ContentType::Playlist,
        "podcast" => ContentType::Podcast,
        "episode" => ContentType::Episode,
        "channel" => ContentType::Channel,
        "artist" => ContentType::Artist,
        _ => ContentType::Link,
    }
}

fn row_to_saved_item(row: &sqlx::sqlite::SqliteRow) -> LutioResult<SavedItem> {
    let saved_at_ms: i64 = row.try_get("saved_at_ms").map_err(map_row_err)?;
    row_to_saved_item_with_saved_at(row, saved_at_ms)
}

fn row_to_saved_item_with_saved_at(
    row: &sqlx::sqlite::SqliteRow,
    saved_at_ms: i64,
) -> LutioResult<SavedItem> {
    let provider_str: String = row.try_get("provider").map_err(map_row_err)?;
    let provider = ProviderId::from_str(&provider_str).map_err(LutioError::Storage)?;
    let ct_str: String = row.try_get("content_type").map_err(map_row_err)?;
    Ok(SavedItem {
        id: row.try_get("id").map_err(map_row_err)?,
        provider,
        content_type: parse_content_type(&ct_str),
        title: row.try_get("title").map_err(map_row_err)?,
        creator: row.try_get("creator").map_err(map_row_err)?,
        creator_url: row.try_get("creator_url").map_err(map_row_err)?,
        thumbnail_url: row.try_get("thumbnail_url").map_err(map_row_err)?,
        external_url: row.try_get("external_url").map_err(map_row_err)?,
        embed_url: row.try_get("embed_url").map_err(map_row_err)?,
        attribution: row.try_get("attribution").map_err(map_row_err)?,
        saved_at_ms,
    })
}

fn quarantine_corrupt_files(db_path: &Path) -> LutioResult<PathBuf> {
    let ts = now_ms();
    let backup_path = PathBuf::from(format!("{}.corrupt.{ts}", db_path.display()));
    if db_path.exists() {
        std::fs::rename(db_path, &backup_path).map_err(|e| {
            LutioError::Storage(format!("Failed moving corrupt DB file to backup: {e}"))
        })?;
    }
    for suffix in ["-wal", "-shm"] {
        let sidecar = PathBuf::from(format!("{}{suffix}", db_path.display()));
        if sidecar.exists() {
            let sidecar_bak = PathBuf::from(format!("{}{suffix}.corrupt.{ts}", db_path.display()));
            let _ = std::fs::rename(&sidecar, &sidecar_bak);
        }
    }
    Ok(backup_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lutio_core::Language;
    use tempfile::tempdir;

    fn sample_item(id: &str) -> SavedItem {
        SavedItem {
            id: id.to_string(),
            provider: ProviderId::YouTube,
            content_type: ContentType::Video,
            title: "Rust Async Overview".to_string(),
            creator: "Demo Channel".to_string(),
            creator_url: Some("https://www.youtube.com/@demo".to_string()),
            thumbnail_url: None,
            external_url: format!("https://www.youtube.com/watch?v={id}"),
            embed_url: Some(format!("https://www.youtube-nocookie.com/embed/{id}")),
            attribution: "Provided by YouTube".to_string(),
            saved_at_ms: now_ms(),
        }
    }

    #[tokio::test]
    async fn favorites_collections_history_and_cache_work() -> LutioResult<()> {
        let db = Storage::open_in_memory().await?;
        let item = sample_item("abc123");
        db.save_favorite(&item).await?;
        assert_eq!(db.list_favorites(None).await?.len(), 1);

        let col = db
            .create_collection("col-1", "Study Mix", Some("Focus items"))
            .await?;
        assert_eq!(col.name, "Study Mix");
        db.add_item_to_collection(&col.id, &item).await?;
        let cols = db.list_collections().await?;
        assert_eq!(cols.first().map(|c| c.item_count), Some(1));
        assert_eq!(db.list_collection_items(&col.id).await?.len(), 1);

        db.record_recent_item(&item).await?;
        assert_eq!(db.list_recent_items(10).await?.len(), 1);

        db.record_search_query("rust tauri", &[ProviderId::YouTube, ProviderId::Spotify])
            .await?;
        assert_eq!(db.list_search_history(10).await?.len(), 1);

        db.cache_put("k1", r#"{"ok":true}"#, 60_000, 20).await?;
        assert_eq!(db.cache_get("k1").await?.as_deref(), Some(r#"{"ok":true}"#));
        assert_eq!(db.clear_cache().await?, 1);
        assert!(db.cache_get("k1").await?.is_none());

        db.clear_history().await?;
        assert!(db.list_recent_items(10).await?.is_empty());
        assert!(db.list_search_history(10).await?.is_empty());

        assert!(db.remove_favorite(ProviderId::YouTube, "abc123").await?);
        assert!(db.list_favorites(None).await?.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn export_and_import_settings_roundtrip() -> LutioResult<()> {
        let db = Storage::open_in_memory().await?;
             let prefs = AppPreferences {
            language: Language::Id,
            reduced_motion: true,
            ..Default::default()
        };
        db.save_preferences(&prefs).await?;
        let export = db.export_settings().await?;
        let json =
            serde_json::to_string(&export).map_err(|e| LutioError::Serialization(e.to_string()))?;

        let db2 = Storage::open_in_memory().await?;
        let imported = db2.import_settings_json(&json).await?;
        assert_eq!(imported.language, Language::Id);
        assert!(imported.reduced_motion);
        assert!(db2
            .import_settings_json(r#"{"schema_version":99}"#)
            .await
            .is_err());
        Ok(())
    }

    #[tokio::test]
    async fn recovers_from_corrupt_sqlite_file() -> LutioResult<()> {
        let dir = tempdir().map_err(|e| LutioError::Storage(e.to_string()))?;
        let db_path = dir.path().join("lutio.db");
        std::fs::write(&db_path, b"NOT_A_VALID_SQLITE_FILE_CORRUPT_DATA")
            .map_err(|e| LutioError::Storage(e.to_string()))?;

        let (storage, recovery) = Storage::open_or_recover(&db_path).await?;
        assert!(recovery.recovered);
        assert!(recovery.backup_path.is_some());
        storage.save_favorite(&sample_item("recovered1")).await?;
        assert_eq!(storage.list_favorites(None).await?.len(), 1);
        storage.close().await;
        Ok(())
    }
}

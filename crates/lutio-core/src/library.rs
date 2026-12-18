use crate::provider::{ContentType, MediaItem, ProviderId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedItem {
    pub id: String,
    pub provider: ProviderId,
    pub content_type: ContentType,
    pub title: String,
    pub creator: String,
    pub creator_url: Option<String>,
    pub thumbnail_url: Option<String>,
    pub external_url: String,
    pub embed_url: Option<String>,
    pub attribution: String,
    pub saved_at_ms: i64,
}

impl SavedItem {
    pub fn from_media(item: &MediaItem, saved_at_ms: i64) -> Self {
        Self {
            id: item.id.clone(),
            provider: item.provider,
            content_type: item.content_type,
            title: item.title.clone(),
            creator: item.creator.clone(),
            creator_url: item.creator_url.clone(),
            thumbnail_url: item.thumbnail_url.clone(),
            external_url: item.external_url.clone(),
            embed_url: item.embed_url.clone(),
            attribution: item.attribution.clone(),
            saved_at_ms,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub item_count: u64,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub entry_id: String,
    pub item: SavedItem,
    pub opened_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchHistoryEntry {
    pub id: i64,
    pub query: String,
    pub providers_csv: String,
    pub searched_at_ms: i64,
}

/// Non-secret provider metadata persisted locally (tokens are stored only in SecretVault).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderConfigRecord {
    pub provider: ProviderId,
    pub enabled: bool,
    pub public_client_id: Option<String>,
    pub privacy_mode: bool,
    pub updated_at_ms: i64,
}

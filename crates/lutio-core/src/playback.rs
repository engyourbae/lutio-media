use crate::provider::{MediaItem, ProviderId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackStatus {
    Idle,
    Loading,
    Playing,
    Paused,
    Ended,
    ExternalOnly,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaybackStateSnapshot {
    pub status: PlaybackStatus,
    pub active_item: Option<MediaItem>,
    pub provider: Option<ProviderId>,
    pub position_ms: Option<u64>,
    pub duration_ms: Option<u64>,
    pub supports_control_sync: bool,
    pub status_note: Option<String>,
}

impl Default for PlaybackStateSnapshot {
    fn default() -> Self {
        Self {
            status: PlaybackStatus::Idle,
            active_item: None,
            provider: None,
            position_ms: None,
            duration_ms: None,
            supports_control_sync: false,
            status_note: None,
        }
    }
}

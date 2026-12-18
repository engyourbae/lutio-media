use crate::library::ProviderConfigRecord;
use crate::provider::ProviderId;
use serde::{Deserialize, Serialize};

pub const SETTINGS_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccentPreset {
    Burgundy,
    VelvetRose,
    DeepPlum,
    ObsidianSlate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Id,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartupPage {
    Home,
    Discover,
    Search,
    Library,
    LastVisited,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivacySettings {
    pub youtube_nocookie_mode: bool,
    pub confirm_external_navigation: bool,
    pub persist_search_history: bool,
    pub persist_activity_history: bool,
    pub show_cookie_disclosure: bool,
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self {
            youtube_nocookie_mode: true,
            confirm_external_navigation: false,
            persist_search_history: true,
            persist_activity_history: true,
            show_cookie_disclosure: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppPreferences {
    pub theme: String,
    pub accent: AccentPreset,
    pub language: Language,
    pub startup_page: StartupPage,
    pub max_cache_entries: u32,
    pub default_search_providers: Vec<ProviderId>,
    pub reduced_motion: bool,
    pub update_notifications: bool,
    pub privacy: PrivacySettings,
}

impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            accent: AccentPreset::Burgundy,
            language: Language::En,
            startup_page: StartupPage::Home,
            max_cache_entries: 120,
            default_search_providers: ProviderId::ALL.to_vec(),
            reduced_motion: false,
            update_notifications: true,
            privacy: PrivacySettings::default(),
        }
    }
}

impl AppPreferences {
    pub fn clamped(mut self) -> Self {
        self.max_cache_entries = self.max_cache_entries.clamp(20, 500);
        if self.theme != "dark" && self.theme != "midnight" {
            self.theme = "dark".to_string();
        }
        if self.default_search_providers.is_empty() {
            self.default_search_providers = ProviderId::ALL.to_vec();
        }
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsExport {
    pub schema_version: u32,
    pub exported_at_ms: i64,
    pub preferences: AppPreferences,
    pub provider_configs: Vec<ProviderConfigRecord>,
}

/// Transparent product policy disclosure — Luti'O never blocks provider ads or injects its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdPrivacyDisclosure {
    pub lutio_injects_ads: bool,
    pub third_party_ads_preserved: bool,
    pub summary: String,
}

impl Default for AdPrivacyDisclosure {
    fn default() -> Self {
        Self {
            lutio_injects_ads: false,
            third_party_ads_preserved: true,
            summary: "Luti'O Media inserts zero advertisements of its own. Embedded players from YouTube, Spotify, and SoundCloud operate under each platform's own terms and may display provider-controlled ads, cookies, or account restrictions.".to_string(),
        }
    }
}

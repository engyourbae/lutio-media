pub mod error;
pub mod library;
pub mod playback;
pub mod provider;
pub mod settings;

pub use error::{LutioError, LutioResult};
pub use library::{Collection, HistoryEntry, ProviderConfigRecord, SavedItem, SearchHistoryEntry};
pub use playback::{PlaybackStateSnapshot, PlaybackStatus};
pub use provider::{
    ConnectionStatus, ContentType, EmbedSpec, MediaDetails, MediaItem, MediaProvider,
    ProviderCapability, ProviderDescriptor, ProviderHealth, ProviderId, SearchPage, SearchQuery,
};
pub use settings::{
    AccentPreset, AdPrivacyDisclosure, AppPreferences, Language, PrivacySettings, SettingsExport,
    StartupPage, SETTINGS_SCHEMA_VERSION,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn provider_id_roundtrip_and_search_urls() {
        for provider in ProviderId::ALL {
            let parsed = ProviderId::from_str(provider.as_str());
            assert_eq!(parsed, Ok(provider));
            let url = provider.external_search_url("rust tauri 2");
            assert!(url.starts_with("https://"));
            assert!(url.contains("rust"));
        }
        assert!(ProviderId::from_str("unknown").is_err());
    }

    #[test]
    fn preferences_clamps_bounds() {
        let prefs = AppPreferences {
            max_cache_entries: 99999,
            theme: "neon-rainbow".to_string(),
            default_search_providers: vec![],
            ..AppPreferences::default()
        }
        .clamped();
        assert_eq!(prefs.max_cache_entries, 500);
        assert_eq!(prefs.theme, "dark");
        assert_eq!(prefs.default_search_providers.len(), 3);
    }

    #[test]
    fn disclosure_honestly_states_third_party_ads_preserved() {
        let disc = AdPrivacyDisclosure::default();
        assert!(!disc.lutio_injects_ads);
        assert!(disc.third_party_ads_preserved);
    }

    #[test]
    fn search_query_limit_clamps() {
        let q = SearchQuery {
            query: "ambient".to_string(),
            providers: vec![ProviderId::YouTube],
            limit_per_provider: 0,
            page_token: None,
        };
        assert_eq!(q.normalized_limit(), 1);
        let q2 = SearchQuery {
            limit_per_provider: 1000,
            ..q
        };
        assert_eq!(q2.normalized_limit(), 25);
    }

    #[test]
    fn error_serializes_with_structured_tag() {
        let err = LutioError::UnsupportedCapability {
            provider: "spotify".to_string(),
            capability: "authorized_search".to_string(),
        };
        let json = serde_json::to_string(&err);
        assert!(json.is_ok());
        let text = json.unwrap_or_default();
        assert!(text.contains("unsupported_capability"));
        assert!(text.contains("spotify"));
    }
}

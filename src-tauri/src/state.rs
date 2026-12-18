use lutio_core::{AppPreferences, LutioResult};
use lutio_search::SearchEngine;
use lutio_security::AesGcmVault;
use lutio_services::ProviderRegistry;
use lutio_storage::{RecoveryInfo, Storage};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

#[derive(Debug)]
pub struct AppState {
    pub storage: Storage,
    pub recovery_info: RecoveryInfo,
    pub registry: Arc<ProviderRegistry>,
    pub search_engine: Arc<SearchEngine>,
    pub vault: Arc<AesGcmVault>,
    pub preferences: RwLock<AppPreferences>,
    pub db_path: PathBuf,
}

impl AppState {
    pub async fn initialize(db_path: PathBuf) -> LutioResult<Self> {
        let (storage, recovery_info) = Storage::open_or_recover(&db_path).await?;
        let preferences = storage.load_preferences().await?;
        // Lazy adapter registration only — zero external network requests at startup.
        let registry = Arc::new(ProviderRegistry::from_env(
            preferences.privacy.youtube_nocookie_mode,
        )?);
        let search_engine = Arc::new(SearchEngine::new(
            Arc::clone(&registry),
            3,
            Duration::from_secs(8),
            preferences.max_cache_entries as usize,
            5 * 60 * 1_000,
        ));
        let vault = Arc::new(AesGcmVault::with_random_key());

        Ok(Self {
            storage,
            recovery_info,
            registry,
            search_engine,
            vault,
            preferences: RwLock::new(preferences),
            db_path,
        })
    }
}

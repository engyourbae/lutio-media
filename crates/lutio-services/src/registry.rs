use crate::{SoundCloudProvider, SpotifyProvider, YouTubeProvider};
use lutio_core::{LutioError, LutioResult, MediaProvider, ProviderDescriptor, ProviderHealth, ProviderId};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Lazy on-demand provider registry.
/// Registering adapters does NOT trigger startup network calls or initialize players.
#[derive(Default)]
pub struct ProviderRegistry {
    providers: RwLock<HashMap<ProviderId, Arc<dyn MediaProvider>>>,
}

impl std::fmt::Debug for ProviderRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let count = self.providers.read().map(|m| m.len()).unwrap_or(0);
        f.debug_struct("ProviderRegistry")
            .field("registered_count", &count)
            .finish()
    }
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_env(youtube_privacy_mode: bool) -> LutioResult<Self> {
        let registry = Self::new();
        let yt_key = std::env::var("YOUTUBE_API_KEY").ok();
        let sp_token = std::env::var("SPOTIFY_ACCESS_TOKEN").ok();
        let sc_token = std::env::var("SOUNDCLOUD_ACCESS_TOKEN").ok();

        registry.register(Arc::new(YouTubeProvider::new(yt_key, youtube_privacy_mode)?))?;
        registry.register(Arc::new(SpotifyProvider::new(sp_token)?))?;
        registry.register(Arc::new(SoundCloudProvider::new(sc_token)?))?;
        Ok(registry)
    }

    pub fn register(&self, provider: Arc<dyn MediaProvider>) -> LutioResult<()> {
        let mut guard = self
            .providers
            .write()
            .map_err(|_| LutioError::ProviderUnavailable("registry".to_string(), "lock poisoned".to_string()))?;
        guard.insert(provider.provider_id(), provider);
        Ok(())
    }

    pub fn get(&self, id: ProviderId) -> LutioResult<Arc<dyn MediaProvider>> {
        let guard = self
            .providers
            .read()
            .map_err(|_| LutioError::ProviderUnavailable("registry".to_string(), "lock poisoned".to_string()))?;
        guard
            .get(&id)
            .cloned()
            .ok_or_else(|| LutioError::NotFound(format!("Provider '{}' is not registered", id.as_str())))
    }

    pub fn list_descriptors(&self) -> Vec<ProviderDescriptor> {
        let Ok(guard) = self.providers.read() else {
            return Vec::new();
        };
        ProviderId::ALL
            .iter()
            .filter_map(|id| guard.get(id).map(|p| p.descriptor()))
            .collect()
    }

    pub async fn health_check_all(&self) -> Vec<ProviderHealth> {
        let providers: Vec<Arc<dyn MediaProvider>> = {
            let Ok(guard) = self.providers.read() else {
                return Vec::new();
            };
            ProviderId::ALL
                .iter()
                .filter_map(|id| guard.get(id).cloned())
                .collect()
        };
        let mut results = Vec::with_capacity(providers.len());
        for p in providers {
            results.push(p.health_check().await);
        }
        results
    }
}

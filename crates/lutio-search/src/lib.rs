pub mod cache;

use cache::BoundedTtlCache;
use lutio_core::{LutioError, MediaItem, ProviderId, SearchQuery};
use lutio_security::sanitize_search_query;
use lutio_services::ProviderRegistry;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderSearchGroup {
    pub provider: ProviderId,
    pub display_name: String,
    pub items: Vec<MediaItem>,
    pub next_page_token: Option<String>,
    pub total_results: Option<u64>,
    pub external_search_url: String,
    pub error: Option<LutioError>,
    pub from_cache: bool,
    pub latency_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedSearchResponse {
    pub normalized_query: String,
    pub groups: Vec<ProviderSearchGroup>,
    pub total_items: usize,
    pub cache_hit: bool,
}

/// Async search aggregator enforcing bounded concurrency, per-provider timeouts,
/// failure isolation, deduplication, and bounded TTL caching.
#[derive(Debug)]
pub struct SearchEngine {
    registry: Arc<ProviderRegistry>,
    concurrency_limit: Arc<Semaphore>,
    per_provider_timeout: Duration,
    cache: BoundedTtlCache<UnifiedSearchResponse>,
}

impl SearchEngine {
    pub fn new(
        registry: Arc<ProviderRegistry>,
        max_concurrency: usize,
        per_provider_timeout: Duration,
        cache_max_entries: usize,
        cache_ttl_ms: i64,
    ) -> Self {
        Self {
            registry,
            concurrency_limit: Arc::new(Semaphore::new(max_concurrency.clamp(1, 6))),
            per_provider_timeout,
            cache: BoundedTtlCache::new(cache_max_entries, cache_ttl_ms),
        }
    }

    pub fn clear_cache(&self) {
        self.cache.clear();
    }

    pub async fn search(&self, raw_query: &SearchQuery) -> UnifiedSearchResponse {
        let normalized = sanitize_search_query(&raw_query.query);
        if normalized.is_empty() {
            return UnifiedSearchResponse {
                normalized_query: normalized,
                groups: Vec::new(),
                total_items: 0,
                cache_hit: false,
            };
        }

        let providers: Vec<ProviderId> = if raw_query.providers.is_empty() {
            ProviderId::ALL.to_vec()
        } else {
            let mut seen = HashSet::new();
            raw_query
                .providers
                .iter()
                .copied()
                .filter(|p| seen.insert(*p))
                .collect()
        };

        let cache_key = format!(
            "{}|{}|{}|{}",
            normalized.to_ascii_lowercase(),
            providers
                .iter()
                .map(|p| p.as_str())
                .collect::<Vec<&str>>()
                .join(","),
            raw_query.normalized_limit(),
            raw_query.page_token.as_deref().unwrap_or("")
        );

        if let Some(mut cached) = self.cache.get(&cache_key) {
            cached.cache_hit = true;
            for g in &mut cached.groups {
                g.from_cache = true;
            }
            return cached;
        }

        let mut tasks = JoinSet::new();
        let clean_query = SearchQuery {
            query: normalized.clone(),
            providers: providers.clone(),
            limit_per_provider: raw_query.normalized_limit(),
            page_token: raw_query.page_token.clone(),
        };

        for provider_id in &providers {
            let pid = *provider_id;
            let registry = Arc::clone(&self.registry);
            let sem = Arc::clone(&self.concurrency_limit);
            let timeout = self.per_provider_timeout;
            let q = clean_query.clone();

            tasks.spawn(async move {
                let start = Instant::now();
                let external_search_url = pid.external_search_url(&q.query);
                let _permit = match sem.acquire_owned().await {
                    Ok(p) => p,
                    Err(_) => {
                        return ProviderSearchGroup {
                            provider: pid,
                            display_name: pid.display_name().to_string(),
                            items: Vec::new(),
                            next_page_token: None,
                            total_results: None,
                            external_search_url,
                            error: Some(LutioError::ProviderUnavailable(
                                pid.as_str().to_string(),
                                "Search semaphore closed".to_string(),
                            )),
                            from_cache: false,
                            latency_ms: start.elapsed().as_millis() as u64,
                        };
                    }
                };

                let adapter = match registry.get(pid) {
                    Ok(a) => a,
                    Err(err) => {
                        return ProviderSearchGroup {
                            provider: pid,
                            display_name: pid.display_name().to_string(),
                            items: Vec::new(),
                            next_page_token: None,
                            total_results: None,
                            external_search_url,
                            error: Some(err),
                            from_cache: false,
                            latency_ms: start.elapsed().as_millis() as u64,
                        };
                    }
                };

                match tokio::time::timeout(timeout, adapter.search(&q)).await {
                    Ok(Ok(page)) => {
                        let mut seen_ids = HashSet::new();
                        let deduped: Vec<MediaItem> = page
                            .items
                            .into_iter()
                            .filter(|item| seen_ids.insert(item.id.clone()))
                            .collect();
                        ProviderSearchGroup {
                            provider: pid,
                            display_name: adapter.display_name().to_string(),
                            items: deduped,
                            next_page_token: page.next_page_token,
                            total_results: page.total_results,
                            external_search_url: page.external_search_url,
                            error: None,
                            from_cache: false,
                            latency_ms: start.elapsed().as_millis() as u64,
                        }
                    }
                    Ok(Err(err)) => ProviderSearchGroup {
                        provider: pid,
                        display_name: adapter.display_name().to_string(),
                        items: Vec::new(),
                        next_page_token: None,
                        total_results: None,
                        external_search_url,
                        error: Some(err),
                        from_cache: false,
                        latency_ms: start.elapsed().as_millis() as u64,
                    },
                    Err(_) => ProviderSearchGroup {
                        provider: pid,
                        display_name: adapter.display_name().to_string(),
                        items: Vec::new(),
                        next_page_token: None,
                        total_results: None,
                        external_search_url,
                        error: Some(LutioError::Timeout(pid.as_str().to_string())),
                        from_cache: false,
                        latency_ms: start.elapsed().as_millis() as u64,
                    },
                }
            });
        }

        let mut groups = Vec::with_capacity(providers.len());
        while let Some(joined) = tasks.join_next().await {
            if let Ok(group) = joined {
                groups.push(group);
            }
        }
        groups.sort_by_key(|g| {
            ProviderId::ALL
                .iter()
                .position(|p| *p == g.provider)
                .unwrap_or(usize::MAX)
        });

        let total_items = groups.iter().map(|g| g.items.len()).sum();
        let response = UnifiedSearchResponse {
            normalized_query: normalized,
            groups,
            total_items,
            cache_hit: false,
        };

        if total_items > 0 {
            self.cache.insert(cache_key, response.clone());
        }

        response
    }

    pub fn build_suggestions(prefix: &str, history: &[String], max_items: usize) -> Vec<String> {
        let needle = sanitize_search_query(prefix).to_ascii_lowercase();
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for entry in history {
            let cleaned = sanitize_search_query(entry);
            let lower = cleaned.to_ascii_lowercase();
            if cleaned.is_empty() || !seen.insert(lower.clone()) {
                continue;
            }
            if needle.is_empty() || lower.starts_with(&needle) || lower.contains(&needle) {
                out.push(cleaned);
            }
            if out.len() >= max_items {
                break;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use lutio_core::{
        ConnectionStatus, ContentType, EmbedSpec, LutioResult, MediaDetails, MediaProvider,
        ProviderCapability, ProviderDescriptor, ProviderHealth, SearchPage,
    };

    struct MockProvider {
        id: ProviderId,
        mode: MockMode,
    }

    enum MockMode {
        Ok(Vec<MediaItem>),
        Fail,
        Slow(u64),
    }

    #[async_trait]
    impl MediaProvider for MockProvider {
        fn provider_id(&self) -> ProviderId {
            self.id
        }
        fn display_name(&self) -> &'static str {
            self.id.display_name()
        }
        fn capabilities(&self) -> Vec<ProviderCapability> {
            vec![ProviderCapability::AuthorizedSearch]
        }
        fn connection_status(&self) -> ConnectionStatus {
            ConnectionStatus::Connected
        }
        fn descriptor(&self) -> ProviderDescriptor {
            ProviderDescriptor {
                provider_id: self.id,
                display_name: self.id.display_name().to_string(),
                capabilities: self.capabilities(),
                connection_status: self.connection_status(),
                official_home_url: self.id.official_home_url().to_string(),
                ad_policy_note: String::new(),
                setup_hint: String::new(),
            }
        }
        async fn search(&self, query: &SearchQuery) -> LutioResult<SearchPage> {
            match &self.mode {
                MockMode::Ok(items) => Ok(SearchPage {
                    provider: self.id,
                    items: items.clone(),
                    next_page_token: None,
                    total_results: Some(items.len() as u64),
                    external_search_url: self.id.external_search_url(&query.query),
                }),
                MockMode::Fail => Err(LutioError::ProviderUnavailable(
                    "mock".into(),
                    "down".into(),
                )),
                MockMode::Slow(ms) => {
                    tokio::time::sleep(Duration::from_millis(*ms)).await;
                    Ok(SearchPage {
                        provider: self.id,
                        items: Vec::new(),
                        next_page_token: None,
                        total_results: Some(0),
                        external_search_url: self.id.external_search_url(&query.query),
                    })
                }
            }
        }
        async fn resolve(&self, _raw_url: &str) -> LutioResult<MediaItem> {
            Err(LutioError::UnsupportedCapability {
                provider: self.id.as_str().into(),
                capability: "resolve".into(),
            })
        }
        async fn get_details(&self, _item_id: &str) -> LutioResult<MediaDetails> {
            Err(LutioError::UnsupportedCapability {
                provider: self.id.as_str().into(),
                capability: "details".into(),
            })
        }
        fn create_embed(&self, _item: &MediaItem, _privacy_mode: bool) -> LutioResult<EmbedSpec> {
            Err(LutioError::UnsupportedCapability {
                provider: self.id.as_str().into(),
                capability: "embed".into(),
            })
        }
        fn open_external(&self, target_url: &str) -> LutioResult<String> {
            Ok(target_url.to_string())
        }
        async fn health_check(&self) -> ProviderHealth {
            ProviderHealth {
                provider: self.id,
                status: ConnectionStatus::Connected,
                checked_at_ms: 0,
                latency_ms: Some(1),
                message: "ok".into(),
            }
        }
    }

    #[tokio::test]
    async fn isolates_provider_failure_and_timeout_while_caching_hits() {
        let reg = Arc::new(ProviderRegistry::new());
        let item = MediaItem {
            id: "dup1".into(),
            provider: ProviderId::YouTube,
            content_type: ContentType::Video,
            title: "Test Video".into(),
            creator: "Creator".into(),
            creator_url: None,
            thumbnail_url: None,
            external_url: "https://www.youtube.com/watch?v=dup1".into(),
            embed_url: None,
            attribution: "YouTube".into(),
            published_at: None,
            duration_ms: None,
        };
        let _ = reg.register(Arc::new(MockProvider {
            id: ProviderId::YouTube,
            mode: MockMode::Ok(vec![item.clone(), item]),
        }));
        let _ = reg.register(Arc::new(MockProvider {
            id: ProviderId::Spotify,
            mode: MockMode::Fail,
        }));
        let _ = reg.register(Arc::new(MockProvider {
            id: ProviderId::SoundCloud,
            mode: MockMode::Slow(300),
        }));

        let engine = SearchEngine::new(reg, 3, Duration::from_millis(80), 32, 60_000);
        let q = SearchQuery {
            query: "  test   query ".into(),
            providers: ProviderId::ALL.to_vec(),
            limit_per_provider: 5,
            page_token: None,
        };
        let res1 = engine.search(&q).await;
        assert!(!res1.cache_hit);
        assert_eq!(res1.normalized_query, "test query");
        assert_eq!(res1.total_items, 1);
        assert!(res1
            .groups
            .iter()
            .find(|g| g.provider == ProviderId::Spotify)
            .and_then(|g| g.error.as_ref())
            .is_some());
        assert!(matches!(
            res1.groups
                .iter()
                .find(|g| g.provider == ProviderId::SoundCloud)
                .and_then(|g| g.error.as_ref()),
            Some(LutioError::Timeout(_))
        ));

        let res2 = engine.search(&q).await;
        assert!(res2.cache_hit);

        engine.clear_cache();
        let res3 = engine.search(&q).await;
        assert!(!res3.cache_hit);
    }

    #[test]
    fn suggestions_filter_and_dedup() {
        let hist = vec![
            "Lo-fi beats".to_string(),
            "lo-fi beats".to_string(),
            "Rust programming".to_string(),
        ];
        let s = SearchEngine::build_suggestions("lo", &hist, 5);
        assert_eq!(s, vec!["Lo-fi beats".to_string()]);
    }
}

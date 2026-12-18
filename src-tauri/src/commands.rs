use crate::error::{CmdResult, CommandError};
use crate::state::AppState;
use lutio_core::{
    AdPrivacyDisclosure, AppPreferences, Collection, EmbedSpec, HistoryEntry, LutioError,
    MediaItem, ProviderConfigRecord, ProviderDescriptor, ProviderHealth, ProviderId, SavedItem,
    SearchHistoryEntry, SearchQuery, SettingsExport,
};
use lutio_search::{SearchEngine, UnifiedSearchResponse};
use lutio_security::{
    generate_oauth_state, generate_pkce_pair, redact_secret, validate_external_url, SecretVault,
};
use lutio_services::{SoundCloudProvider, SpotifyProvider, YouTubeProvider};
use lutio_storage::{now_ms, RecoveryInfo};
use serde::Serialize;
use std::str::FromStr;
use std::sync::Arc;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

#[derive(Debug, Serialize)]
pub struct BootstrapInfo {
    pub app_version: String,
    pub runtime: String,
    pub preferences: AppPreferences,
    pub providers: Vec<ProviderDescriptor>,
    pub recovery: RecoveryInfo,
    pub disclosure: AdPrivacyDisclosure,
}

#[derive(Debug, Serialize)]
pub struct PkceInitResponse {
    pub provider: ProviderId,
    pub code_challenge: String,
    pub code_challenge_method: String,
    pub state: String,
}

fn parse_provider(raw: &str) -> CmdResult<ProviderId> {
    ProviderId::from_str(raw).map_err(|e| CommandError::from(LutioError::InvalidInput(e)))
}

#[tauri::command]
pub async fn get_bootstrap_info(state: State<'_, AppState>) -> CmdResult<BootstrapInfo> {
    let preferences = state.preferences.read().await.clone();
    Ok(BootstrapInfo {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        runtime: "tauri-desktop".to_string(),
        preferences,
        providers: state.registry.list_descriptors(),
        recovery: state.recovery_info.clone(),
        disclosure: AdPrivacyDisclosure::default(),
    })
}

#[tauri::command]
pub async fn list_providers(state: State<'_, AppState>) -> CmdResult<Vec<ProviderDescriptor>> {
    Ok(state.registry.list_descriptors())
}

#[tauri::command]
pub async fn check_providers_health(state: State<'_, AppState>) -> CmdResult<Vec<ProviderHealth>> {
    Ok(state.registry.health_check_all().await)
}

#[tauri::command]
pub async fn configure_provider_credential(
    state: State<'_, AppState>,
    provider: String,
    secret_value: String,
) -> CmdResult<ProviderDescriptor> {
    let pid = parse_provider(&provider)?;
    let trimmed = secret_value.trim().to_string();
    let vault_key = format!("provider_credential:{}", pid.as_str());

    if trimmed.is_empty() {
        state.vault.delete_secret(&vault_key)?;
        tracing::info!(
            provider = pid.as_str(),
            "Cleared in-session provider credential"
        );
    } else {
        state.vault.store_secret(&vault_key, &trimmed)?;
        tracing::info!(
            provider = pid.as_str(),
            secret = %redact_secret(&trimmed),
            "Stored encrypted provider credential in session vault"
        );
    }

    let prefs = state.preferences.read().await.clone();
    let opt = if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    };
    match pid {
        ProviderId::YouTube => {
            let adapter = YouTubeProvider::new(opt, prefs.privacy.youtube_nocookie_mode)?;
            state.registry.register(Arc::new(adapter))?;
        }
        ProviderId::Spotify => {
            let adapter = SpotifyProvider::new(opt)?;
            state.registry.register(Arc::new(adapter))?;
        }
        ProviderId::SoundCloud => {
            let adapter = SoundCloudProvider::new(opt)?;
            state.registry.register(Arc::new(adapter))?;
        }
    }
    state.search_engine.clear_cache();
    let updated = state.registry.get(pid)?;
    Ok(updated.descriptor())
}

#[tauri::command]
pub async fn init_pkce_challenge(
    state: State<'_, AppState>,
    provider: String,
) -> CmdResult<PkceInitResponse> {
    let pid = parse_provider(&provider)?;
    let pair = generate_pkce_pair()?;
    let oauth_state = generate_oauth_state();
    state
        .vault
        .store_secret(&format!("pkce_verifier:{}", pid.as_str()), &pair.verifier)?;
    state
        .vault
        .store_secret(&format!("oauth_state:{}", pid.as_str()), &oauth_state)?;
    Ok(PkceInitResponse {
        provider: pid,
        code_challenge: pair.challenge.clone(),
        code_challenge_method: pair.method.to_string(),
        state: oauth_state,
    })
}

#[tauri::command]
pub async fn unified_search(
    state: State<'_, AppState>,
    query: SearchQuery,
) -> CmdResult<UnifiedSearchResponse> {
    let result = state.search_engine.search(&query).await;
    let prefs = state.preferences.read().await.clone();
    if prefs.privacy.persist_search_history && !result.normalized_query.is_empty() {
        let providers = if query.providers.is_empty() {
            ProviderId::ALL.to_vec()
        } else {
            query.providers.clone()
        };
        let _ = state
            .storage
            .record_search_query(&result.normalized_query, &providers)
            .await;
    }
    Ok(result)
}

#[tauri::command]
pub async fn get_search_suggestions(
    state: State<'_, AppState>,
    prefix: String,
) -> CmdResult<Vec<String>> {
    let history = state.storage.list_search_history(40).await?;
    let queries: Vec<String> = history.into_iter().map(|h| h.query).collect();
    Ok(SearchEngine::build_suggestions(&prefix, &queries, 8))
}

#[tauri::command]
pub async fn resolve_media_url(
    state: State<'_, AppState>,
    raw_url: String,
) -> CmdResult<MediaItem> {
    let (pid, _) = lutio_security::validate_provider_url(&raw_url)?;
    let adapter = state.registry.get(pid)?;
    let item = adapter.resolve(&raw_url).await?;
    Ok(item)
}

#[tauri::command]
pub async fn create_media_embed(
    state: State<'_, AppState>,
    item: MediaItem,
) -> CmdResult<EmbedSpec> {
    let prefs = state.preferences.read().await.clone();
    let adapter = state.registry.get(item.provider)?;
    let spec = adapter.create_embed(&item, prefs.privacy.youtube_nocookie_mode)?;
    if prefs.privacy.persist_activity_history {
        let saved = SavedItem::from_media(&item, now_ms());
        let _ = state.storage.record_recent_item(&saved).await;
    }
    Ok(spec)
}

#[tauri::command]
pub async fn open_external_url(app: AppHandle, raw_url: String) -> CmdResult<String> {
    let validated = validate_external_url(&raw_url)?;
    app.opener()
        .open_url(validated.as_str(), None::<&str>)
        .map_err(|e| {
            CommandError::from(LutioError::ProviderUnavailable(
                "opener".to_string(),
                format!("Failed launching external browser: {e}"),
            ))
        })?;
    Ok(validated.to_string())
}

#[tauri::command]
pub async fn list_favorites(
    state: State<'_, AppState>,
    provider: Option<String>,
) -> CmdResult<Vec<SavedItem>> {
    let pid = match provider {
        Some(ref p) if !p.trim().is_empty() => Some(parse_provider(p)?),
        _ => None,
    };
    Ok(state.storage.list_favorites(pid).await?)
}

#[tauri::command]
pub async fn save_favorite(state: State<'_, AppState>, item: MediaItem) -> CmdResult<SavedItem> {
    let saved = SavedItem::from_media(&item, now_ms());
    state.storage.save_favorite(&saved).await?;
    Ok(saved)
}

#[tauri::command]
pub async fn remove_favorite(
    state: State<'_, AppState>,
    provider: String,
    id: String,
) -> CmdResult<bool> {
    let pid = parse_provider(&provider)?;
    Ok(state.storage.remove_favorite(pid, &id).await?)
}

#[tauri::command]
pub async fn list_collections(state: State<'_, AppState>) -> CmdResult<Vec<Collection>> {
    Ok(state.storage.list_collections().await?)
}

#[tauri::command]
pub async fn create_collection(
    state: State<'_, AppState>,
    id: String,
    name: String,
    description: Option<String>,
) -> CmdResult<Collection> {
    Ok(state
        .storage
        .create_collection(&id, &name, description.as_deref())
        .await?)
}

#[tauri::command]
pub async fn add_to_collection(
    state: State<'_, AppState>,
    collection_id: String,
    item: MediaItem,
) -> CmdResult<()> {
    let saved = SavedItem::from_media(&item, now_ms());
    state
        .storage
        .add_item_to_collection(&collection_id, &saved)
        .await?;
    Ok(())
}

#[tauri::command]
pub async fn list_collection_items(
    state: State<'_, AppState>,
    collection_id: String,
) -> CmdResult<Vec<SavedItem>> {
    Ok(state.storage.list_collection_items(&collection_id).await?)
}

#[tauri::command]
pub async fn delete_collection(
    state: State<'_, AppState>,
    collection_id: String,
) -> CmdResult<bool> {
    Ok(state.storage.delete_collection(&collection_id).await?)
}

#[tauri::command]
pub async fn list_recent_items(
    state: State<'_, AppState>,
    limit: u32,
) -> CmdResult<Vec<HistoryEntry>> {
    Ok(state.storage.list_recent_items(limit).await?)
}

#[tauri::command]
pub async fn list_search_history(
    state: State<'_, AppState>,
    limit: u32,
) -> CmdResult<Vec<SearchHistoryEntry>> {
    Ok(state.storage.list_search_history(limit).await?)
}

#[tauri::command]
pub async fn clear_history(state: State<'_, AppState>) -> CmdResult<()> {
    state.storage.clear_history().await?;
    Ok(())
}

#[tauri::command]
pub async fn clear_cache(state: State<'_, AppState>) -> CmdResult<u64> {
    state.search_engine.clear_cache();
    Ok(state.storage.clear_cache().await?)
}

#[tauri::command]
pub async fn get_preferences(state: State<'_, AppState>) -> CmdResult<AppPreferences> {
    Ok(state.preferences.read().await.clone())
}

#[tauri::command]
pub async fn update_preferences(
    state: State<'_, AppState>,
    preferences: AppPreferences,
) -> CmdResult<AppPreferences> {
    let saved = state.storage.save_preferences(&preferences).await?;
    let mut guard = state.preferences.write().await;
    *guard = saved.clone();
    Ok(saved)
}

#[tauri::command]
pub async fn save_provider_config(
    state: State<'_, AppState>,
    config: ProviderConfigRecord,
) -> CmdResult<()> {
    state.storage.save_provider_config(&config).await?;
    Ok(())
}

#[tauri::command]
pub async fn export_settings(state: State<'_, AppState>) -> CmdResult<SettingsExport> {
    Ok(state.storage.export_settings().await?)
}

#[tauri::command]
pub async fn import_settings(
    state: State<'_, AppState>,
    raw_json: String,
) -> CmdResult<AppPreferences> {
    let imported = state.storage.import_settings_json(&raw_json).await?;
    let mut guard = state.preferences.write().await;
    *guard = imported.clone();
    Ok(imported)
}

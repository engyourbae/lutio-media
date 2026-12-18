pub mod commands;
pub mod error;
pub mod state;

use state::AppState;
use tauri::Manager;
use tracing_subscriber::EnvFilter;

fn init_tracing() {
    let env_filter = std::env::var("LUTIO_LOG_LEVEL")
        .ok()
        .and_then(|lvl| EnvFilter::try_new(lvl).ok())
        .unwrap_or_else(|| EnvFilter::new("info"));

    let _ = tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .json()
        .try_init();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    init_tracing();

    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Failed resolving app data dir: {e}"))?;
            let db_path = data_dir.join("lutio_media.db");

            let app_state = tauri::async_runtime::block_on(AppState::initialize(db_path))
                .map_err(|e| format!("Failed initializing Luti'O Media state: {e}"))?;

            if app_state.recovery_info.recovered {
                tracing::warn!(
                    backup = ?app_state.recovery_info.backup_path,
                    "SQLite database corruption was detected and automatically recovered"
                );
            }

            app.manage(app_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_bootstrap_info,
            commands::list_providers,
            commands::check_providers_health,
            commands::configure_provider_credential,
            commands::init_pkce_challenge,
            commands::unified_search,
            commands::get_search_suggestions,
            commands::resolve_media_url,
            commands::create_media_embed,
            commands::open_external_url,
            commands::list_favorites,
            commands::save_favorite,
            commands::remove_favorite,
            commands::list_collections,
            commands::create_collection,
            commands::add_to_collection,
            commands::list_collection_items,
            commands::delete_collection,
            commands::list_recent_items,
            commands::list_search_history,
            commands::clear_history,
            commands::clear_cache,
            commands::get_preferences,
            commands::update_preferences,
            commands::save_provider_config,
            commands::export_settings,
            commands::import_settings,
        ]);

    if let Err(err) = builder.run(tauri::generate_context!()) {
        tracing::error!(error = %err, "Luti'O Media desktop runtime terminated with error");
    }
}

#[cfg(test)]
mod tests {
    use super::error::CommandError;
    use lutio_core::LutioError;

    #[test]
    fn command_error_maps_codes_consistently() {
        let ce = CommandError::from(LutioError::UnsafeUrl("http blocked".into()));
        assert_eq!(ce.code, "unsafe_url");
        assert!(ce.message.contains("http blocked"));
    }
}

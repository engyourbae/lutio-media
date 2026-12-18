use lutio_security::{
    compute_s256_challenge, parse_provider_url, sanitize_search_query, validate_external_url,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn lutio_wasm_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[wasm_bindgen]
pub fn normalize_search_query(raw_query: &str) -> String {
    sanitize_search_query(raw_query)
}

#[wasm_bindgen]
pub fn validate_external_url_wasm(raw_url: &str) -> Result<String, JsValue> {
    validate_external_url(raw_url)
        .map(|u| u.to_string())
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn detect_provider_url(raw_url: &str, youtube_privacy_mode: bool) -> Result<String, JsValue> {
    let resolved = parse_provider_url(raw_url, youtube_privacy_mode)
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    serde_json::to_string(&resolved).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn build_embed_url(raw_url: &str, youtube_privacy_mode: bool) -> Result<String, JsValue> {
    let resolved = parse_provider_url(raw_url, youtube_privacy_mode)
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    resolved
        .embed_url
        .ok_or_else(|| JsValue::from_str("This URL type does not expose an official embed player"))
}

#[wasm_bindgen]
pub fn pkce_s256_challenge(verifier: &str) -> Result<String, JsValue> {
    compute_s256_challenge(verifier).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_query_and_url_helpers_work_natively() {
        assert_eq!(
            normalize_search_query("  ambient\nmusic  "),
            "ambient music"
        );
        assert_eq!(lutio_wasm_version(), env!("CARGO_PKG_VERSION"));
        assert!(parse_provider_url("https://open.spotify.com/album/123456", true).is_ok());
        assert!(validate_external_url("javascript:void(0)").is_err());
    }
}

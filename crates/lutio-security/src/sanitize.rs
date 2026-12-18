use lutio_core::{LutioError, LutioResult};

pub const MAX_QUERY_LEN: usize = 200;
pub const MAX_COLLECTION_NAME_LEN: usize = 80;

/// Normalizes and strips non-whitespace control characters from search queries.
pub fn sanitize_search_query(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control() || c.is_whitespace())
        .collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<&str>>().join(" ");
    collapsed.chars().take(MAX_QUERY_LEN).collect()
}

pub fn validate_collection_name(raw: &str) -> LutioResult<String> {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control() || c.is_whitespace())
        .collect();
    let trimmed = cleaned.split_whitespace().collect::<Vec<&str>>().join(" ");
    if trimmed.is_empty() {
        return Err(LutioError::InvalidInput(
            "Collection name cannot be empty".to_string(),
        ));
    }
    if trimmed.chars().count() > MAX_COLLECTION_NAME_LEN {
        return Err(LutioError::InvalidInput(format!(
            "Collection name must not exceed {MAX_COLLECTION_NAME_LEN} characters"
        )));
    }
    Ok(trimmed)
}

/// Redacts secrets for structured tracing logs (never log raw keys or OAuth tokens).
pub fn redact_secret(secret: &str) -> String {
    if secret.trim().is_empty() {
        return "<unset>".to_string();
    }
    let len = secret.chars().count();
    if len <= 6 {
        return "<redacted>".to_string();
    }
    let suffix: String = secret.chars().skip(len - 4).collect();
    format!("***{suffix}")
}

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Structured domain errors shared across desktop, search, storage, and WASM layers.
#[derive(Debug, Error, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "code", content = "message", rename_all = "snake_case")]
pub enum LutioError {
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("URL rejected by security policy: {0}")]
    UnsafeUrl(String),

    #[error("Unsupported provider URL: {0}")]
    UnsupportedUrl(String),

    #[error("Capability '{capability}' is not supported by provider '{provider}'")]
    UnsupportedCapability {
        provider: String,
        capability: String,
    },

    #[error("Provider '{0}' is not configured with required credentials")]
    NotConfigured(String),

    #[error("Authentication required or expired for provider '{0}'")]
    AuthExpired(String),

    #[error("Provider '{provider}' rate limit reached; retry after {retry_after_secs:?}s")]
    RateLimited {
        provider: String,
        retry_after_secs: Option<u64>,
    },

    #[error("Provider '{0}' temporarily unavailable: {1}")]
    ProviderUnavailable(String, String),

    #[error("Network request failed for '{provider}': {detail}")]
    Network { provider: String, detail: String },

    #[error("Request timed out for '{0}'")]
    Timeout(String),

    #[error("Storage operation failed: {0}")]
    Storage(String),

    #[error("Database corruption detected and recovered from backup: {0}")]
    DatabaseRecovered(String),

    #[error("Security vault error: {0}")]
    Security(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Item not found: {0}")]
    NotFound(String),
}

pub type LutioResult<T> = Result<T, LutioError>;

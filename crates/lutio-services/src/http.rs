use lutio_core::{LutioError, LutioResult};
use reqwest::Client;
use std::time::Duration;

pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(8);
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);

pub fn build_production_client() -> LutioResult<Client> {
    Client::builder()
        .https_only(true)
        .timeout(DEFAULT_TIMEOUT)
        .connect_timeout(CONNECT_TIMEOUT)
        .redirect(reqwest::redirect::Policy::limited(4))
        .user_agent("LutioMedia/0.1.0 (+https://github.com/lutiomedia/lutio-media)")
        .build()
        .map_err(|e| LutioError::Network {
            provider: "http".to_string(),
            detail: format!("Failed building HTTPS client: {e}"),
        })
}

#[cfg(any(test, feature = "test-support"))]
pub fn build_test_client() -> LutioResult<Client> {
    Client::builder()
        .timeout(Duration::from_secs(2))
        .connect_timeout(Duration::from_secs(2))
        .build()
        .map_err(|e| LutioError::Network {
            provider: "http-test".to_string(),
            detail: format!("Failed building test client: {e}"),
        })
}

pub fn map_http_status(
    provider: &str,
    status: reqwest::StatusCode,
    retry_after: Option<u64>,
) -> LutioError {
    match status.as_u16() {
        401 | 403 => LutioError::AuthExpired(provider.to_string()),
        404 => LutioError::NotFound(format!("{provider} resource not found")),
        429 => LutioError::RateLimited {
            provider: provider.to_string(),
            retry_after_secs: retry_after,
        },
        500..=599 => LutioError::ProviderUnavailable(
            provider.to_string(),
            format!("HTTP {}", status.as_u16()),
        ),
        other => LutioError::Network {
            provider: provider.to_string(),
            detail: format!("Unexpected HTTP status {other}"),
        },
    }
}

pub fn map_reqwest_error(provider: &str, err: reqwest::Error) -> LutioError {
    if err.is_timeout() {
        LutioError::Timeout(provider.to_string())
    } else {
        LutioError::Network {
            provider: provider.to_string(),
            detail: err.to_string(),
        }
    }
}

pub fn current_time_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

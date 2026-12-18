use lutio_core::LutioError;
use serde::Serialize;

/// IPC-serializable error payload returned by Tauri commands.
#[derive(Debug, Clone, Serialize)]
pub struct CommandError {
    pub code: String,
    pub message: String,
}

impl From<LutioError> for CommandError {
    fn from(err: LutioError) -> Self {
        let code = match &err {
            LutioError::InvalidInput(_) => "invalid_input",
            LutioError::UnsafeUrl(_) => "unsafe_url",
            LutioError::UnsupportedUrl(_) => "unsupported_url",
            LutioError::UnsupportedCapability { .. } => "unsupported_capability",
            LutioError::NotConfigured(_) => "not_configured",
            LutioError::AuthExpired(_) => "auth_expired",
            LutioError::RateLimited { .. } => "rate_limited",
            LutioError::ProviderUnavailable(_, _) => "provider_unavailable",
            LutioError::Network { .. } => "network",
            LutioError::Timeout(_) => "timeout",
            LutioError::Storage(_) => "storage",
            LutioError::DatabaseRecovered(_) => "database_recovered",
            LutioError::Security(_) => "security",
            LutioError::Serialization(_) => "serialization",
            LutioError::NotFound(_) => "not_found",
        };
        Self {
            code: code.to_string(),
            message: err.to_string(),
        }
    }
}

pub type CmdResult<T> = Result<T, CommandError>;

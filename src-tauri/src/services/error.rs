/// Typed errors for the Rust core. Commands map them to a serializable
/// message (`Result<T, String>`), services keep the structure.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("configuration error: {0}")]
    Config(String),
    #[error("network error: {0}")]
    Network(String),
    #[error("authentication error: {0}")]
    Auth(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("service unavailable: {0}")]
    Unavailable(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// Commands expose `Result<T, String>`; this lets `?` convert typed errors.
impl From<AppError> for String {
    fn from(error: AppError) -> Self {
        error.to_string()
    }
}

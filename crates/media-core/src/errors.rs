//! Media backend error types.

/// Errors originating from media backends.
#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    /// A backend-level I/O or initialization failure.
    #[error("backend error: {0}")]
    Backend(String),

    /// A decoding failure.
    #[error("decode error: {0}")]
    Decode(String),

    /// A probe / metadata-extraction failure.
    #[error("probe error: {0}")]
    Probe(String),

    /// An audio normalization failure.
    #[error("normalizer error: {0}")]
    Normalizer(String),
}

/// Convenience alias for `std::result::Result<T, MediaError>`.
pub type Result<T> = std::result::Result<T, MediaError>;


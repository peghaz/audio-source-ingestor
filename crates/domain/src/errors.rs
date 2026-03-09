//! Domain-level error types.

/// Errors originating in domain logic.
#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    /// The requested source type is not supported by any registered backend.
    #[error("unsupported source type: {0}")]
    UnsupportedSourceType(String),

    /// An operation was attempted on a source that has not been opened.
    #[error("source is not open")]
    SourceNotOpen,

    /// The stream has been fully consumed.
    #[error("end of stream")]
    EndOfStream,

    /// Catch-all for unexpected internal failures.
    #[error("internal error: {0}")]
    Internal(String),
}

/// Convenience alias for `std::result::Result<T, DomainError>`.
pub type Result<T> = std::result::Result<T, DomainError>;


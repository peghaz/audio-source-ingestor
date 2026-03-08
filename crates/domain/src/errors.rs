#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    #[error("unsupported source type: {0}")]
    UnsupportedSourceType(String),

    #[error("source is not open")]
    SourceNotOpen,

    #[error("end of stream")]
    EndOfStream,

    #[error("internal error: {0}")]
    Internal(String),
}

pub type Result<T> = std::result::Result<T, DomainError>;


#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    #[error("backend error: {0}")]
    Backend(String),

    #[error("decode error: {0}")]
    Decode(String),

    #[error("probe error: {0}")]
    Probe(String),

    #[error("normalizer error: {0}")]
    Normalizer(String),
}

pub type Result<T> = std::result::Result<T, MediaError>;


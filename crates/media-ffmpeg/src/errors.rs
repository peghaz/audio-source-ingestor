//! FFmpeg-specific error types.

/// Errors specific to the FFmpeg backend.
#[derive(Debug, thiserror::Error)]
pub enum FfmpegError {
    /// FFmpeg library initialization failed.
    #[error("FFmpeg init failed: {0}")]
    Init(String),

    /// A decoding operation failed.
    #[error("decode error: {0}")]
    Decode(String),

    /// A resampling operation failed.
    #[error("resample error: {0}")]
    Resample(String),

    /// A probe / metadata-extraction operation failed.
    #[error("probe error: {0}")]
    Probe(String),
}

impl From<FfmpegError> for media_core::MediaError {
    fn from(e: FfmpegError) -> Self {
        media_core::MediaError::Backend(e.to_string())
    }
}

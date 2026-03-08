#[derive(Debug, thiserror::Error)]
pub enum FfmpegError {
    #[error("FFmpeg init failed: {0}")]
    Init(String),

    #[error("decode error: {0}")]
    Decode(String),

    #[error("resample error: {0}")]
    Resample(String),

    #[error("probe error: {0}")]
    Probe(String),
}

impl From<FfmpegError> for media_core::MediaError {
    fn from(e: FfmpegError) -> Self {
        media_core::MediaError::Backend(e.to_string())
    }
}

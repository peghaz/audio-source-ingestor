#[derive(Debug, thiserror::Error)]
pub enum GstreamerError {
    #[error("GStreamer init failed: {0}")]
    Init(String),

    #[error("pipeline error: {0}")]
    Pipeline(String),

    #[error("caps negotiation failed: {0}")]
    Caps(String),

    #[error("bus error: {0}")]
    Bus(String),

    #[error("appsink error: {0}")]
    AppSink(String),
}

impl From<GstreamerError> for media_core::MediaError {
    fn from(e: GstreamerError) -> Self {
        media_core::MediaError::Backend(e.to_string())
    }
}

//! GStreamer-specific error types.

/// Errors specific to the GStreamer backend.
#[derive(Debug, thiserror::Error)]
pub enum GstreamerError {
    /// GStreamer library initialization failed.
    #[error("GStreamer init failed: {0}")]
    Init(String),

    /// A pipeline-level error occurred.
    #[error("pipeline error: {0}")]
    Pipeline(String),

    /// Caps negotiation could not produce compatible formats.
    #[error("caps negotiation failed: {0}")]
    Caps(String),

    /// The GStreamer bus reported an error.
    #[error("bus error: {0}")]
    Bus(String),

    /// The appsink element encountered an error.
    #[error("appsink error: {0}")]
    AppSink(String),
}

impl From<GstreamerError> for media_core::MediaError {
    fn from(e: GstreamerError) -> Self {
        media_core::MediaError::Backend(e.to_string())
    }
}

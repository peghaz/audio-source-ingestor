use async_trait::async_trait;

use domain::{PCMFrameBatch, SourceMetadata, SourceSpec};
use media_core::{MediaBackend, MediaError, Result};

/// Primary `MediaBackend` implementation backed by GStreamer.
///
/// Uses `gstreamer-app`'s `appsink` to pull decoded PCM frames
/// from a dynamically constructed GStreamer pipeline.
#[derive(Default)]
pub struct GstreamerBackend {
    opened: bool,
    metadata: Option<SourceMetadata>,
}

impl GstreamerBackend {
    pub fn new() -> Self {
        Self::default()
    }

    /// Initialize the GStreamer runtime. Must be called once before any pipeline use.
    pub fn init() -> Result<()> {
        gstreamer::init().map_err(|e| MediaError::Backend(e.to_string()))
    }
}

#[async_trait]
impl MediaBackend for GstreamerBackend {
    async fn open(&mut self, spec: &SourceSpec) -> Result<()> {
        Self::init()?;
        self.metadata = Some(SourceMetadata {
            source_id: spec.source_id().to_string(),
            container_format: None,
            codec: None,
            sample_rate: Some(16_000),
            channels: Some(1),
            duration_ms: None,
        });
        self.opened = true;
        tracing::info!(source_id = %spec.source_id(), "GStreamer backend opened (stub)");
        Ok(())
    }

    async fn read_frames(&mut self) -> Result<Option<PCMFrameBatch>> {
        if !self.opened {
            return Err(MediaError::Backend("backend not open".into()));
        }
        // Stub: return None to signal end-of-stream
        Ok(None)
    }

    async fn probe(&self) -> Result<SourceMetadata> {
        self.metadata
            .clone()
            .ok_or_else(|| MediaError::Backend("metadata unavailable".into()))
    }

    async fn close(&mut self) -> Result<()> {
        self.opened = false;
        tracing::info!("GStreamer backend closed");
        Ok(())
    }
}

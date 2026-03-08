use async_trait::async_trait;

use domain::{PCMFrameBatch, SourceMetadata, SourceSpec};
use media_core::{MediaBackend, MediaError, Result};

/// Secondary `MediaBackend` implementation backed by FFmpeg.
///
/// Kept behind a narrow adapter boundary because `ffmpeg-next` is
/// in maintenance mode.
#[derive(Default)]
pub struct FfmpegBackend {
    opened: bool,
    metadata: Option<SourceMetadata>,
}

impl FfmpegBackend {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl MediaBackend for FfmpegBackend {
    async fn open(&mut self, spec: &SourceSpec) -> Result<()> {
        self.metadata = Some(SourceMetadata {
            source_id: spec.source_id().to_string(),
            container_format: None,
            codec: None,
            sample_rate: Some(16_000),
            channels: Some(1),
            duration_ms: None,
        });
        self.opened = true;
        tracing::info!(source_id = %spec.source_id(), "FFmpeg backend opened (stub)");
        Ok(())
    }

    async fn read_frames(&mut self) -> Result<Option<PCMFrameBatch>> {
        if !self.opened {
            return Err(MediaError::Backend("backend not open".into()));
        }
        Ok(None)
    }

    async fn probe(&self) -> Result<SourceMetadata> {
        self.metadata
            .clone()
            .ok_or_else(|| MediaError::Backend("metadata unavailable".into()))
    }

    async fn close(&mut self) -> Result<()> {
        self.opened = false;
        tracing::info!("FFmpeg backend closed");
        Ok(())
    }
}

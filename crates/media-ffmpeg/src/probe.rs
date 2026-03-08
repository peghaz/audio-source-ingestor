use async_trait::async_trait;

use domain::{SourceMetadata, SourceSpec};
use media_core::{MediaError, MediaProbe, Result};

/// FFmpeg-based media probe (stub).
pub struct FfmpegProbe;

impl FfmpegProbe {
    pub fn new() -> Self {
        Self
    }
}

impl Default for FfmpegProbe {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl MediaProbe for FfmpegProbe {
    async fn probe(&self, spec: &SourceSpec) -> Result<SourceMetadata> {
        Ok(SourceMetadata {
            source_id: spec.source_id().to_string(),
            container_format: None,
            codec: None,
            sample_rate: Some(16_000),
            channels: Some(1),
            duration_ms: None,
        })
    }
}

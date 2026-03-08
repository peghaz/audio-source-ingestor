use async_trait::async_trait;

use domain::{SourceMetadata, SourceSpec};
use media_core::{MediaProbe, Result};

/// GStreamer-based media probe (stub).
pub struct GstreamerProbe;

impl GstreamerProbe {
    pub fn new() -> Self {
        Self
    }
}

impl Default for GstreamerProbe {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl MediaProbe for GstreamerProbe {
    async fn probe(&self, spec: &SourceSpec) -> Result<SourceMetadata> {
        // Stub: return minimal metadata derived from the spec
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

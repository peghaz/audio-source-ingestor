//! Audio feature extraction consumer.

use async_trait::async_trait;
use domain::AudioChunk;

use crate::consumer::{AudioChunkConsumer, Result};

/// Feature extraction consumer (stub).
pub struct FeatureExtractionEngine;

#[async_trait]
impl AudioChunkConsumer for FeatureExtractionEngine {
    async fn consume(&self, chunk: AudioChunk) -> Result<()> {
        tracing::debug!(chunk_id = %chunk.chunk_id, "feature extraction (stub)");
        Ok(())
    }
}

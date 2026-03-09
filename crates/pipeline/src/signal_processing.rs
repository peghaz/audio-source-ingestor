//! Audio signal processing consumer.

use async_trait::async_trait;
use domain::AudioChunk;

use crate::consumer::{AudioChunkConsumer, Result};

/// Signal processing consumer (stub).
pub struct SignalProcessingEngine;

#[async_trait]
impl AudioChunkConsumer for SignalProcessingEngine {
    async fn consume(&self, chunk: AudioChunk) -> Result<()> {
        tracing::debug!(chunk_id = %chunk.chunk_id, "signal processing (stub)");
        Ok(())
    }
}

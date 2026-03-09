//! Audio summarization consumer.

use async_trait::async_trait;
use domain::AudioChunk;

use crate::consumer::{AudioChunkConsumer, Result};

/// Summarization consumer (stub).
pub struct SummarizationEngine;

#[async_trait]
impl AudioChunkConsumer for SummarizationEngine {
    async fn consume(&self, chunk: AudioChunk) -> Result<()> {
        tracing::debug!(chunk_id = %chunk.chunk_id, "summarization (stub)");
        Ok(())
    }
}

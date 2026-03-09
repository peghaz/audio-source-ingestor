//! Automatic speech recognition consumer.

use async_trait::async_trait;
use domain::AudioChunk;

use crate::consumer::{AudioChunkConsumer, Result};

/// Automatic Speech Recognition consumer (stub).
pub struct AsrEngine;

#[async_trait]
impl AudioChunkConsumer for AsrEngine {
    async fn consume(&self, chunk: AudioChunk) -> Result<()> {
        tracing::debug!(chunk_id = %chunk.chunk_id, "ASR processing (stub)");
        Ok(())
    }
}

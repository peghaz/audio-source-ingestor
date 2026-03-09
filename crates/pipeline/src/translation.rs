//! Audio translation consumer.

use async_trait::async_trait;
use domain::AudioChunk;

use crate::consumer::{AudioChunkConsumer, Result};

/// Translation consumer (stub).
pub struct TranslationEngine;

#[async_trait]
impl AudioChunkConsumer for TranslationEngine {
    async fn consume(&self, chunk: AudioChunk) -> Result<()> {
        tracing::debug!(chunk_id = %chunk.chunk_id, "translation (stub)");
        Ok(())
    }
}

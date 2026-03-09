//! Fan-out pipeline for dispatching chunks to consumers.

use domain::AudioChunk;

use crate::consumer::{AudioChunkConsumer, Result};

/// Fan-out pipeline that dispatches each [`AudioChunk`] to all registered consumers.
pub struct ProcessingPipeline {
    consumers: Vec<Box<dyn AudioChunkConsumer>>,
}

impl ProcessingPipeline {
    /// Create a pipeline with the given consumers.
    pub fn new(consumers: Vec<Box<dyn AudioChunkConsumer>>) -> Self {
        Self { consumers }
    }

    /// Send a chunk to every consumer. Stops at the first error.
    pub async fn process(&self, chunk: AudioChunk) -> Result<()> {
        for consumer in &self.consumers {
            consumer.consume(chunk.clone()).await?;
        }
        Ok(())
    }
}


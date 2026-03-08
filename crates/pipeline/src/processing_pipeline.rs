use domain::AudioChunk;

use crate::consumer::{AudioChunkConsumer, Result};

/// Fan-out pipeline that dispatches audio chunks to all registered consumers.
pub struct ProcessingPipeline {
    consumers: Vec<Box<dyn AudioChunkConsumer>>,
}

impl ProcessingPipeline {
    pub fn new(consumers: Vec<Box<dyn AudioChunkConsumer>>) -> Self {
        Self { consumers }
    }

    pub async fn process(&self, chunk: AudioChunk) -> Result<()> {
        for consumer in &self.consumers {
            consumer.consume(chunk.clone()).await?;
        }
        Ok(())
    }
}


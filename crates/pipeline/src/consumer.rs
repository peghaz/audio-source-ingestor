use async_trait::async_trait;
use domain::AudioChunk;

pub type Result<T> = std::result::Result<T, PipelineError>;

#[derive(Debug, thiserror::Error)]
pub enum PipelineError {
    #[error("consumer failure: {0}")]
    Consumer(String),
}

/// Trait for downstream consumers of processed audio chunks.
#[async_trait]
pub trait AudioChunkConsumer: Send + Sync {
    async fn consume(&self, chunk: AudioChunk) -> Result<()>;
}

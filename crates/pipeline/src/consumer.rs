//! The [`AudioChunkConsumer`] trait and pipeline error types.

use async_trait::async_trait;
use domain::AudioChunk;

/// Convenience alias for `std::result::Result<T, PipelineError>`.
pub type Result<T> = std::result::Result<T, PipelineError>;

/// Errors originating in the processing pipeline.
#[derive(Debug, thiserror::Error)]
pub enum PipelineError {
    /// A downstream consumer failed to process a chunk.
    #[error("consumer failure: {0}")]
    Consumer(String),
}

/// Trait for downstream consumers of processed audio chunks.
#[async_trait]
pub trait AudioChunkConsumer: Send + Sync {
    async fn consume(&self, chunk: AudioChunk) -> Result<()>;
}

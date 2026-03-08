pub mod asr;
pub mod consumer;
pub mod feature_extraction;
pub mod processing_pipeline;
pub mod signal_processing;
pub mod summarization;
pub mod translation;

pub use consumer::{AudioChunkConsumer, PipelineError, Result};
pub use processing_pipeline::ProcessingPipeline;

/// A logging consumer useful for debugging.
pub struct LoggingConsumer;

#[async_trait::async_trait]
impl AudioChunkConsumer for LoggingConsumer {
    async fn consume(&self, chunk: domain::AudioChunk) -> Result<()> {
        tracing::info!(
            chunk_id = %chunk.chunk_id,
            seq = chunk.sequence_no,
            start_ms = chunk.start_time_ms,
            end_ms = chunk.end_time_ms,
            "consumed audio chunk"
        );
        Ok(())
    }
}

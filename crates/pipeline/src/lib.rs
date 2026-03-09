//! Downstream processing pipeline for audio chunks.
//!
//! After audio is chunked, each [`domain::AudioChunk`] is dispatched through a
//! [`ProcessingPipeline`] that fans out to all registered
//! [`AudioChunkConsumer`]s.  Built-in consumer stubs are provided for:
//!
//! * Automatic speech recognition ([`asr::AsrEngine`])
//! * Feature extraction ([`feature_extraction::FeatureExtractionEngine`])
//! * Signal processing ([`signal_processing::SignalProcessingEngine`])
//! * Summarization ([`summarization::SummarizationEngine`])
//! * Translation ([`translation::TranslationEngine`])

pub mod asr;
pub mod consumer;
pub mod feature_extraction;
pub mod kafka_asr;
pub mod processing_pipeline;
pub mod signal_processing;
pub mod summarization;
pub mod translation;

pub use consumer::{AudioChunkConsumer, PipelineError, Result};
pub use kafka_asr::KafkaAsrProducer;
pub use processing_pipeline::ProcessingPipeline;

/// A simple logging consumer useful for debugging and development.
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

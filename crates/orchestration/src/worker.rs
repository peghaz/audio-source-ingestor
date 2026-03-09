//! The ingestion worker — core read→chunk→dispatch loop.
//!
//! Spawns an `ffmpeg` subprocess that reads audio from any source type
//! and outputs raw PCM. The worker reads PCM batches, assembles them
//! into fixed-duration chunks, and dispatches each chunk to the
//! processing pipeline (which includes the Kafka ASR producer).

use chunking::ChunkAssembler;
use domain::SourceSpec;
use pipeline::ProcessingPipeline;
use sources::FfmpegProcessSource;
use tokio::sync::watch;

/// The ingestion worker runs the core read→chunk→dispatch loop.
pub struct IngestionWorker {
    source: FfmpegProcessSource,
    chunker: ChunkAssembler,
    pipeline: ProcessingPipeline,
    shutdown_rx: watch::Receiver<bool>,
}

impl IngestionWorker {
    /// Create a worker for the given source spec.
    pub fn new(
        spec: SourceSpec,
        session_id: String,
        chunk_duration_ms: u64,
        pipeline: ProcessingPipeline,
        shutdown_rx: watch::Receiver<bool>,
    ) -> Self {
        let source_uri = spec.source_uri().to_owned();
        Self {
            source: FfmpegProcessSource::new(spec),
            chunker: ChunkAssembler::with_context(chunk_duration_ms, session_id, source_uri),
            pipeline,
            shutdown_rx,
        }
    }

    /// Run the ingestion loop until end-of-stream or shutdown signal.
    pub async fn run(mut self) -> anyhow::Result<()> {
        self.source.open().map_err(|e| anyhow::anyhow!(e))?;
        tracing::info!("ingestion worker started");

        loop {
            // Check for shutdown signal
            if *self.shutdown_rx.borrow() {
                tracing::info!("worker received shutdown signal");
                break;
            }

            tokio::select! {
                batch_result = self.source.read_batch() => {
                    match batch_result {
                        Ok(Some(batch)) => {
                            if let Some(chunk) = self.chunker.push(batch) {
                                self.pipeline
                                    .process(chunk)
                                    .await
                                    .map_err(|e| anyhow::anyhow!("pipeline error: {e}"))?;
                            }
                        }
                        Ok(None) => {
                            tracing::info!("end of stream reached");
                            break;
                        }
                        Err(e) => {
                            tracing::error!(error = %e, "source read error");
                            return Err(anyhow::anyhow!(e));
                        }
                    }
                }
                _ = self.shutdown_rx.changed() => {
                    tracing::info!("worker received shutdown signal");
                    break;
                }
            }
        }

        // Flush any remaining buffered audio
        if let Some(chunk) = self.chunker.flush() {
            self.pipeline
                .process(chunk)
                .await
                .map_err(|e| anyhow::anyhow!("pipeline error: {e}"))?;
        }

        self.source.close().await;
        tracing::info!("ingestion worker stopped");
        Ok(())
    }
}

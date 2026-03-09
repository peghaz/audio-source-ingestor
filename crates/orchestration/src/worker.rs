//! The ingestion worker — core read→chunk→dispatch loop.

use chunking::ChunkAssembler;
use domain::AudioSource;
use pipeline::ProcessingPipeline;

/// The ingestion worker runs the core read→decode→normalize→chunk→dispatch loop.
pub struct IngestionWorker {
    source: Box<dyn AudioSource>,
    chunker: ChunkAssembler,
    pipeline: ProcessingPipeline,
}

impl IngestionWorker {
    /// Create a worker with the given source, chunker, and pipeline.
    pub fn new(
        source: Box<dyn AudioSource>,
        chunker: ChunkAssembler,
        pipeline: ProcessingPipeline,
    ) -> Self {
        Self {
            source,
            chunker,
            pipeline,
        }
    }

    /// Run the ingestion loop until end-of-stream, then flush and close.
    pub async fn run(mut self) -> anyhow::Result<()> {
        self.source.open().await?;
        tracing::info!("ingestion worker started");

        while let Some(_packet) = self.source.read_packet().await? {
            // Future implementation:
            // 1. decode packet -> PCMFrameBatch
            // 2. normalize
            // 3. push to chunker
            // 4. if chunk ready, pipeline.process(chunk).await?
        }

        // Flush any remaining buffered data
        if let Some(chunk) = self.chunker.flush() {
            self.pipeline
                .process(chunk)
                .await
                .map_err(|e| anyhow::anyhow!("pipeline error: {e}"))?;
        }

        self.source.close().await?;
        tracing::info!("ingestion worker stopped");
        Ok(())
    }
}

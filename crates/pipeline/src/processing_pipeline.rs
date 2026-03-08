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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consumer::PipelineError;
    use bytes::Bytes;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    fn sample_chunk() -> AudioChunk {
        AudioChunk {
            chunk_id: "test-chunk-0".into(),
            samples: Bytes::from_static(&[1, 2, 3, 4]),
            sample_rate: 16_000,
            channels: 1,
            sample_format: "s16le".into(),
            start_time_ms: 0,
            end_time_ms: 5000,
            sequence_no: 0,
        }
    }

    /// Tracks how many times consume() was called.
    struct CountingConsumer {
        count: Arc<AtomicUsize>,
    }

    #[async_trait::async_trait]
    impl AudioChunkConsumer for CountingConsumer {
        async fn consume(&self, _chunk: AudioChunk) -> Result<()> {
            self.count.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }
    }

    /// Always fails on consume.
    struct FailingConsumer;

    #[async_trait::async_trait]
    impl AudioChunkConsumer for FailingConsumer {
        async fn consume(&self, _chunk: AudioChunk) -> Result<()> {
            Err(PipelineError::Consumer("intentional failure".into()))
        }
    }

    #[tokio::test]
    async fn process_with_no_consumers_succeeds() {
        let pipeline = ProcessingPipeline::new(vec![]);
        pipeline.process(sample_chunk()).await.unwrap();
    }

    #[tokio::test]
    async fn process_fans_out_to_all_consumers() {
        let count1 = Arc::new(AtomicUsize::new(0));
        let count2 = Arc::new(AtomicUsize::new(0));
        let count3 = Arc::new(AtomicUsize::new(0));

        let pipeline = ProcessingPipeline::new(vec![
            Box::new(CountingConsumer {
                count: Arc::clone(&count1),
            }),
            Box::new(CountingConsumer {
                count: Arc::clone(&count2),
            }),
            Box::new(CountingConsumer {
                count: Arc::clone(&count3),
            }),
        ]);

        pipeline.process(sample_chunk()).await.unwrap();

        assert_eq!(count1.load(Ordering::Relaxed), 1);
        assert_eq!(count2.load(Ordering::Relaxed), 1);
        assert_eq!(count3.load(Ordering::Relaxed), 1);
    }

    #[tokio::test]
    async fn process_multiple_chunks() {
        let count = Arc::new(AtomicUsize::new(0));
        let pipeline = ProcessingPipeline::new(vec![Box::new(CountingConsumer {
            count: Arc::clone(&count),
        })]);

        for _ in 0..5 {
            pipeline.process(sample_chunk()).await.unwrap();
        }

        assert_eq!(count.load(Ordering::Relaxed), 5);
    }

    #[tokio::test]
    async fn failing_consumer_returns_error() {
        let pipeline = ProcessingPipeline::new(vec![Box::new(FailingConsumer)]);
        let result = pipeline.process(sample_chunk()).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("intentional failure"));
    }

    #[tokio::test]
    async fn failing_consumer_short_circuits() {
        let count = Arc::new(AtomicUsize::new(0));
        let pipeline = ProcessingPipeline::new(vec![
            Box::new(FailingConsumer),
            Box::new(CountingConsumer {
                count: Arc::clone(&count),
            }),
        ]);

        let _ = pipeline.process(sample_chunk()).await;
        // Second consumer should not have been called
        assert_eq!(count.load(Ordering::Relaxed), 0);
    }
}

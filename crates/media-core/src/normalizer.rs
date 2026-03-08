use domain::{PCMFrameBatch, Result as DomainResult};

pub trait AudioNormalizer: Send + Sync {
    fn normalize(&self, frames: PCMFrameBatch) -> DomainResult<PCMFrameBatch>;
}

#[derive(Debug, Default)]
pub struct PassthroughNormalizer;

impl AudioNormalizer for PassthroughNormalizer {
    fn normalize(&self, frames: PCMFrameBatch) -> DomainResult<PCMFrameBatch> {
        Ok(frames)
    }
}

/// A normalization pipeline that applies a sequence of normalizers in order.
pub struct NormalizationPipeline {
    steps: Vec<Box<dyn AudioNormalizer>>,
}

impl NormalizationPipeline {
    pub fn new(steps: Vec<Box<dyn AudioNormalizer>>) -> Self {
        Self { steps }
    }

    pub fn normalize(&self, mut frames: PCMFrameBatch) -> DomainResult<PCMFrameBatch> {
        for step in &self.steps {
            frames = step.normalize(frames)?;
        }
        Ok(frames)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;

    fn sample_batch() -> PCMFrameBatch {
        PCMFrameBatch {
            samples: Bytes::from(vec![1u8, 2, 3, 4]),
            sample_rate: 16_000,
            channels: 1,
            sample_format: "s16le".into(),
            frame_count: 2,
            start_time_ms: 0,
            end_time_ms: 100,
        }
    }

    #[test]
    fn passthrough_normalizer_preserves_data() {
        let norm = PassthroughNormalizer;
        let input = sample_batch();
        let output = norm.normalize(input).unwrap();
        assert_eq!(output.samples, Bytes::from(vec![1u8, 2, 3, 4]));
        assert_eq!(output.sample_rate, 16_000);
        assert_eq!(output.channels, 1);
        assert_eq!(output.frame_count, 2);
    }

    #[test]
    fn pipeline_with_no_steps_passes_through() {
        let pipeline = NormalizationPipeline::new(vec![]);
        let input = sample_batch();
        let output = pipeline.normalize(input).unwrap();
        assert_eq!(output.samples, Bytes::from(vec![1u8, 2, 3, 4]));
    }

    #[test]
    fn pipeline_with_passthrough_preserves_data() {
        let pipeline = NormalizationPipeline::new(vec![
            Box::new(PassthroughNormalizer),
            Box::new(PassthroughNormalizer),
        ]);
        let input = sample_batch();
        let output = pipeline.normalize(input).unwrap();
        assert_eq!(output.samples, Bytes::from(vec![1u8, 2, 3, 4]));
    }

    /// A test normalizer that doubles every sample byte.
    struct DoublingNormalizer;
    impl AudioNormalizer for DoublingNormalizer {
        fn normalize(&self, mut frames: PCMFrameBatch) -> DomainResult<PCMFrameBatch> {
            let doubled: Vec<u8> = frames.samples.iter().map(|b| b.wrapping_mul(2)).collect();
            frames.samples = Bytes::from(doubled);
            Ok(frames)
        }
    }

    #[test]
    fn pipeline_applies_steps_in_order() {
        let pipeline = NormalizationPipeline::new(vec![
            Box::new(DoublingNormalizer),
            Box::new(DoublingNormalizer),
        ]);
        let input = sample_batch(); // [1, 2, 3, 4]
        let output = pipeline.normalize(input).unwrap();
        // 1*2*2=4, 2*2*2=8, 3*2*2=12, 4*2*2=16
        assert_eq!(output.samples.as_ref(), &[4, 8, 12, 16]);
    }
}

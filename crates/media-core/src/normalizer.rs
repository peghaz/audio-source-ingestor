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


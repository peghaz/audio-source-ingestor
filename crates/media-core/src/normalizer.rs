//! Audio normalization traits and helpers.

use domain::{PCMFrameBatch, Result as DomainResult};

/// Single-step audio normalizer.
pub trait AudioNormalizer: Send + Sync {
    /// Normalize a frame batch in place and return the result.
    fn normalize(&self, frames: PCMFrameBatch) -> DomainResult<PCMFrameBatch>;
}

/// A no-op normalizer that passes frames through unchanged.
#[derive(Debug, Default)]
pub struct PassthroughNormalizer;

impl AudioNormalizer for PassthroughNormalizer {
    fn normalize(&self, frames: PCMFrameBatch) -> DomainResult<PCMFrameBatch> {
        Ok(frames)
    }
}

/// A normalization pipeline that applies a sequence of [`AudioNormalizer`]s in order.
pub struct NormalizationPipeline {
    steps: Vec<Box<dyn AudioNormalizer>>,
}

impl NormalizationPipeline {
    /// Create a pipeline from an ordered list of normalization steps.
    pub fn new(steps: Vec<Box<dyn AudioNormalizer>>) -> Self {
        Self { steps }
    }

    /// Run all normalization steps in sequence.
    pub fn normalize(&self, mut frames: PCMFrameBatch) -> DomainResult<PCMFrameBatch> {
        for step in &self.steps {
            frames = step.normalize(frames)?;
        }
        Ok(frames)
    }
}


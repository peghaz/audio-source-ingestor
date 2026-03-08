use bytes::Bytes;
use domain::PCMFrameBatch;
use media_core::{
    AudioNormalizer, MediaError, NormalizationPipeline, PassthroughNormalizer,
};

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

// === PassthroughNormalizer tests ===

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

// === NormalizationPipeline tests ===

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
    fn normalize(&self, mut frames: PCMFrameBatch) -> domain::Result<PCMFrameBatch> {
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

// === MediaError tests ===

#[test]
fn display_backend() {
    let e = MediaError::Backend("gst init failed".into());
    assert_eq!(e.to_string(), "backend error: gst init failed");
}

#[test]
fn display_decode() {
    let e = MediaError::Decode("corrupt frame".into());
    assert_eq!(e.to_string(), "decode error: corrupt frame");
}

#[test]
fn display_probe() {
    let e = MediaError::Probe("file not found".into());
    assert_eq!(e.to_string(), "probe error: file not found");
}

#[test]
fn display_normalizer() {
    let e = MediaError::Normalizer("clipping".into());
    assert_eq!(e.to_string(), "normalizer error: clipping");
}

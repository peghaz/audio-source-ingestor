use bytes::Bytes;
use chunking::{BackpressureController, ChunkAssembler, ChunkPolicy, JitterBuffer};
use domain::PCMFrameBatch;

// === ChunkAssembler tests ===

fn make_batch(start_ms: u64, end_ms: u64, data: &[u8]) -> PCMFrameBatch {
    PCMFrameBatch {
        samples: Bytes::copy_from_slice(data),
        sample_rate: 16_000,
        channels: 1,
        sample_format: "s16le".into(),
        frame_count: data.len() / 2,
        start_time_ms: start_ms,
        end_time_ms: end_ms,
    }
}

#[test]
fn push_below_threshold_returns_none() {
    let mut assembler = ChunkAssembler::new(5000);
    let result = assembler.push(make_batch(0, 2000, &[1, 2, 3, 4]));
    assert!(result.is_none());
}

#[test]
fn push_at_threshold_returns_chunk() {
    let mut assembler = ChunkAssembler::new(5000);
    assembler.push(make_batch(0, 3000, &[1, 2]));
    let result = assembler.push(make_batch(3000, 6000, &[3, 4]));
    assert!(result.is_some());
    let chunk = result.unwrap();
    assert_eq!(chunk.chunk_id, "chunk-0");
    assert_eq!(chunk.sequence_no, 0);
    assert_eq!(chunk.start_time_ms, 0);
    assert_eq!(chunk.end_time_ms, 6000);
    assert_eq!(chunk.samples.as_ref(), &[1, 2, 3, 4]);
}

#[test]
fn sequence_number_increments() {
    let mut assembler = ChunkAssembler::new(1000);
    let c0 = assembler.push(make_batch(0, 1500, &[1, 2]));
    assert!(c0.is_some());
    assert_eq!(c0.unwrap().sequence_no, 0);

    let c1 = assembler.push(make_batch(1500, 3000, &[3, 4]));
    assert!(c1.is_some());
    assert_eq!(c1.unwrap().sequence_no, 1);
}

#[test]
fn flush_returns_partial_chunk() {
    let mut assembler = ChunkAssembler::new(5000);
    assembler.push(make_batch(0, 2000, &[10, 20, 30]));
    let flushed = assembler.flush();
    assert!(flushed.is_some());
    let chunk = flushed.unwrap();
    assert_eq!(chunk.samples.as_ref(), &[10, 20, 30]);
    assert_eq!(chunk.start_time_ms, 0);
    assert_eq!(chunk.end_time_ms, 2000);
}

#[test]
fn flush_empty_returns_none() {
    let mut assembler = ChunkAssembler::new(5000);
    assert!(assembler.flush().is_none());
}

#[test]
fn flush_after_emit_returns_none() {
    let mut assembler = ChunkAssembler::new(1000);
    let _ = assembler.push(make_batch(0, 2000, &[1, 2]));
    // Chunk was emitted, buffer should be empty
    assert!(assembler.flush().is_none());
}

#[test]
fn chunk_preserves_sample_format() {
    let mut assembler = ChunkAssembler::new(100);
    let batch = PCMFrameBatch {
        samples: Bytes::from_static(&[1, 2]),
        sample_rate: 44_100,
        channels: 2,
        sample_format: "f32le".into(),
        frame_count: 1,
        start_time_ms: 0,
        end_time_ms: 200,
    };
    let chunk = assembler.push(batch).unwrap();
    assert_eq!(chunk.sample_rate, 44_100);
    assert_eq!(chunk.channels, 2);
    assert_eq!(chunk.sample_format, "f32le");
}

#[test]
fn multiple_pushes_accumulate_data() {
    let mut assembler = ChunkAssembler::new(5000);
    assembler.push(make_batch(0, 1000, &[1, 2]));
    assembler.push(make_batch(1000, 2000, &[3, 4]));
    assembler.push(make_batch(2000, 3000, &[5, 6]));
    // Still below 5000ms
    let flushed = assembler.flush().unwrap();
    assert_eq!(flushed.samples.as_ref(), &[1, 2, 3, 4, 5, 6]);
    assert_eq!(flushed.start_time_ms, 0);
    assert_eq!(flushed.end_time_ms, 3000);
}

// === JitterBuffer tests ===

fn make_jitter_batch(start_ms: u64, end_ms: u64) -> PCMFrameBatch {
    PCMFrameBatch {
        samples: Bytes::from_static(&[0; 32]),
        sample_rate: 16_000,
        channels: 1,
        sample_format: "s16le".into(),
        frame_count: 16,
        start_time_ms: start_ms,
        end_time_ms: end_ms,
    }
}

#[test]
fn jitter_new_buffer_is_empty() {
    let buf = JitterBuffer::new(500);
    assert_eq!(buf.size_ms(), 0);
    assert_eq!(buf.max_buffer_ms(), 500);
}

#[test]
fn jitter_push_increases_size() {
    let mut buf = JitterBuffer::new(1000);
    buf.push(make_jitter_batch(0, 100));
    assert_eq!(buf.size_ms(), 100);
}

#[test]
fn jitter_push_multiple_accumulates() {
    let mut buf = JitterBuffer::new(1000);
    buf.push(make_jitter_batch(0, 100));
    buf.push(make_jitter_batch(100, 250));
    buf.push(make_jitter_batch(250, 400));
    assert_eq!(buf.size_ms(), 400); // 100 + 150 + 150
}

#[test]
fn jitter_pop_ready_drains_all() {
    let mut buf = JitterBuffer::new(1000);
    buf.push(make_jitter_batch(0, 100));
    buf.push(make_jitter_batch(100, 200));
    let frames = buf.pop_ready();
    assert_eq!(frames.len(), 2);
    assert_eq!(buf.size_ms(), 0);
}

#[test]
fn jitter_pop_ready_on_empty_returns_empty_vec() {
    let mut buf = JitterBuffer::new(1000);
    let frames = buf.pop_ready();
    assert!(frames.is_empty());
}

#[test]
fn jitter_size_ms_zero_duration_frames() {
    let mut buf = JitterBuffer::new(1000);
    buf.push(make_jitter_batch(500, 500)); // zero-duration
    assert_eq!(buf.size_ms(), 0);
}

// === ChunkPolicy tests ===

#[test]
fn chunk_policy_default_values() {
    let policy = ChunkPolicy::default();
    assert_eq!(policy.target_duration_ms, 5_000);
    assert_eq!(policy.max_latency_ms, 10_000);
    assert!(policy.emit_partial_on_stop);
}

#[test]
fn chunk_policy_serde_roundtrip() {
    let policy = ChunkPolicy {
        target_duration_ms: 3_000,
        max_latency_ms: 8_000,
        emit_partial_on_stop: false,
    };
    let json = serde_json::to_string(&policy).unwrap();
    let back: ChunkPolicy = serde_json::from_str(&json).unwrap();
    assert_eq!(back.target_duration_ms, 3_000);
    assert_eq!(back.max_latency_ms, 8_000);
    assert!(!back.emit_partial_on_stop);
}

// === BackpressureController tests ===

#[test]
fn backpressure_default_values() {
    let bp = BackpressureController::default();
    assert!(bp.can_accept());
    assert_eq!(bp.current_load(), 0.0);
}

#[test]
fn backpressure_can_accept_when_empty() {
    let bp = BackpressureController::new(10);
    assert!(bp.can_accept());
}

#[test]
fn backpressure_can_accept_when_full() {
    let mut bp = BackpressureController::new(2);
    bp.on_produced();
    bp.on_produced();
    assert!(!bp.can_accept());
}

#[test]
fn backpressure_on_consumed_frees_capacity() {
    let mut bp = BackpressureController::new(2);
    bp.on_produced();
    bp.on_produced();
    assert!(!bp.can_accept());
    bp.on_consumed();
    assert!(bp.can_accept());
}

#[test]
fn backpressure_current_load_calculation() {
    let mut bp = BackpressureController::new(4);
    bp.on_produced();
    assert!((bp.current_load() - 0.25).abs() < f64::EPSILON);
    bp.on_produced();
    assert!((bp.current_load() - 0.5).abs() < f64::EPSILON);
}

#[test]
fn backpressure_current_load_zero_max_returns_one() {
    let bp = BackpressureController::new(0);
    assert!((bp.current_load() - 1.0).abs() < f64::EPSILON);
}

#[test]
fn backpressure_on_consumed_does_not_underflow() {
    let mut bp = BackpressureController::new(10);
    bp.on_consumed(); // already at 0
    assert_eq!(bp.current_load(), 0.0);
    assert!(bp.can_accept());
}

#[test]
fn backpressure_on_produced_saturates() {
    let mut bp = BackpressureController::new(2);
    // Produce way more than max — should not panic
    for _ in 0..100 {
        bp.on_produced();
    }
    assert!(!bp.can_accept());
}

#[test]
fn backpressure_full_load_is_one() {
    let mut bp = BackpressureController::new(5);
    for _ in 0..5 {
        bp.on_produced();
    }
    assert!((bp.current_load() - 1.0).abs() < f64::EPSILON);
}

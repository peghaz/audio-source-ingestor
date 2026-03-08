use bytes::BytesMut;
use domain::{AudioChunk, PCMFrameBatch};

/// Assembles `PCMFrameBatch`es into fixed-duration `AudioChunk`s.
pub struct ChunkAssembler {
    target_chunk_ms: u64,
    sequence_no: u64,
    buffer: BytesMut,
    start_time_ms: Option<u64>,
    last_end_time_ms: Option<u64>,
    sample_rate: u32,
    channels: u16,
    sample_format: String,
}

impl ChunkAssembler {
    pub fn new(target_chunk_ms: u64) -> Self {
        Self {
            target_chunk_ms,
            sequence_no: 0,
            buffer: BytesMut::new(),
            start_time_ms: None,
            last_end_time_ms: None,
            sample_rate: 16_000,
            channels: 1,
            sample_format: "s16le".to_string(),
        }
    }

    /// Push a frame batch and optionally get back a completed chunk.
    pub fn push(&mut self, frames: PCMFrameBatch) -> Option<AudioChunk> {
        if self.start_time_ms.is_none() {
            self.start_time_ms = Some(frames.start_time_ms);
        }

        self.sample_rate = frames.sample_rate;
        self.channels = frames.channels;
        self.sample_format = frames.sample_format.clone();
        self.last_end_time_ms = Some(frames.end_time_ms);
        self.buffer.extend_from_slice(&frames.samples);

        let start = self.start_time_ms.unwrap_or(0);
        let end = self.last_end_time_ms.unwrap_or(start);

        if end.saturating_sub(start) < self.target_chunk_ms {
            return None;
        }

        let chunk = AudioChunk {
            chunk_id: format!("chunk-{}", self.sequence_no),
            samples: std::mem::take(&mut self.buffer).freeze(),
            sample_rate: self.sample_rate,
            channels: self.channels,
            sample_format: self.sample_format.clone(),
            start_time_ms: start,
            end_time_ms: end,
            sequence_no: self.sequence_no,
        };

        self.sequence_no += 1;
        self.start_time_ms = None;
        self.last_end_time_ms = None;

        Some(chunk)
    }

    /// Flush any remaining buffered data as a partial chunk.
    pub fn flush(&mut self) -> Option<AudioChunk> {
        if self.buffer.is_empty() {
            return None;
        }

        let start = self.start_time_ms.unwrap_or(0);
        let end = self.last_end_time_ms.unwrap_or(start);

        let chunk = AudioChunk {
            chunk_id: format!("chunk-{}", self.sequence_no),
            samples: std::mem::take(&mut self.buffer).freeze(),
            sample_rate: self.sample_rate,
            channels: self.channels,
            sample_format: self.sample_format.clone(),
            start_time_ms: start,
            end_time_ms: end,
            sequence_no: self.sequence_no,
        };

        self.sequence_no += 1;
        self.start_time_ms = None;
        self.last_end_time_ms = None;

        Some(chunk)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;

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
        assembler.push(make_batch(0, 1500, &[1, 2]));
        let c0 = assembler.push(make_batch(1500, 3000, &[3, 4]));
        // First chunk should not have emitted yet from the first push
        // but second push triggers it
        // Actually, let's reconstruct: push(0..1500) with target 1000 => 1500 >= 1000 => emit!
        // Wait, let me re-read the logic: end.saturating_sub(start) < target?
        // push(0, 1500): start=0, end=1500, 1500-0=1500 >= 1000 => emit chunk-0
        // push(1500, 3000): start=1500, end=3000, 1500 >= 1000 => emit chunk-1
        // So both should return Some
        // Let me fix the test
        let _ = c0; // actually this was from push #2
        // Let me redo this properly:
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
}

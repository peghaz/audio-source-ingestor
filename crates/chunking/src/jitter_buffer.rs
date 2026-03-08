use domain::PCMFrameBatch;

/// Reorder and smooth out-of-order or delayed frame batches.
///
/// For live/network sources, frames may arrive with jitter.
/// This buffer holds frames until they can be released in order.
pub struct JitterBuffer {
    buffer: Vec<PCMFrameBatch>,
    max_buffer_ms: u64,
}

impl JitterBuffer {
    pub fn new(max_buffer_ms: u64) -> Self {
        Self {
            buffer: Vec::new(),
            max_buffer_ms,
        }
    }

    /// Push a frame batch into the jitter buffer.
    pub fn push(&mut self, frames: PCMFrameBatch) {
        self.buffer.push(frames);
    }

    /// Pop all frames that are ready for consumption (in order).
    pub fn pop_ready(&mut self) -> Vec<PCMFrameBatch> {
        // Stub: drain everything in order
        std::mem::take(&mut self.buffer)
    }

    /// Current buffer size in milliseconds.
    pub fn size_ms(&self) -> u64 {
        self.buffer
            .iter()
            .map(|f| f.end_time_ms.saturating_sub(f.start_time_ms))
            .sum()
    }

    pub fn max_buffer_ms(&self) -> u64 {
        self.max_buffer_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;

    fn make_batch(start_ms: u64, end_ms: u64) -> PCMFrameBatch {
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
    fn new_buffer_is_empty() {
        let buf = JitterBuffer::new(500);
        assert_eq!(buf.size_ms(), 0);
        assert_eq!(buf.max_buffer_ms(), 500);
    }

    #[test]
    fn push_increases_size() {
        let mut buf = JitterBuffer::new(1000);
        buf.push(make_batch(0, 100));
        assert_eq!(buf.size_ms(), 100);
    }

    #[test]
    fn push_multiple_accumulates() {
        let mut buf = JitterBuffer::new(1000);
        buf.push(make_batch(0, 100));
        buf.push(make_batch(100, 250));
        buf.push(make_batch(250, 400));
        assert_eq!(buf.size_ms(), 400); // 100 + 150 + 150
    }

    #[test]
    fn pop_ready_drains_all() {
        let mut buf = JitterBuffer::new(1000);
        buf.push(make_batch(0, 100));
        buf.push(make_batch(100, 200));
        let frames = buf.pop_ready();
        assert_eq!(frames.len(), 2);
        assert_eq!(buf.size_ms(), 0);
    }

    #[test]
    fn pop_ready_on_empty_returns_empty_vec() {
        let mut buf = JitterBuffer::new(1000);
        let frames = buf.pop_ready();
        assert!(frames.is_empty());
    }

    #[test]
    fn size_ms_zero_duration_frames() {
        let mut buf = JitterBuffer::new(1000);
        buf.push(make_batch(500, 500)); // zero-duration
        assert_eq!(buf.size_ms(), 0);
    }
}

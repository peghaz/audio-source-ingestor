//! Jitter buffer for reordering out-of-order frames.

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
    /// Create a new buffer with the given maximum buffer duration.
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

    /// Return the maximum buffer duration in milliseconds.
    pub fn max_buffer_ms(&self) -> u64 {
        self.max_buffer_ms
    }
}


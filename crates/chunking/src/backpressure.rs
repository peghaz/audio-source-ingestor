//! Backpressure monitoring for the chunking pipeline.

/// Backpressure controller for the chunking pipeline.
///
/// Tracks how many items are pending between producer and consumer
/// and signals when downstream cannot keep up.
pub struct BackpressureController {
    max_pending: usize,
    current_pending: usize,
}

impl BackpressureController {
    /// Create a controller with the given maximum pending count.
    pub fn new(max_pending: usize) -> Self {
        Self {
            max_pending,
            current_pending: 0,
        }
    }

    /// Return `true` if the pipeline can accept another item.
    pub fn can_accept(&self) -> bool {
        self.current_pending < self.max_pending
    }

    /// Return the current load as a fraction in `[0.0, 1.0]`.
    pub fn current_load(&self) -> f64 {
        if self.max_pending == 0 {
            return 1.0;
        }
        self.current_pending as f64 / self.max_pending as f64
    }

    /// Record that one item was produced.
    pub fn on_produced(&mut self) {
        self.current_pending = self.current_pending.saturating_add(1);
    }

    /// Record that one item was consumed.
    pub fn on_consumed(&mut self) {
        self.current_pending = self.current_pending.saturating_sub(1);
    }
}

impl Default for BackpressureController {
    fn default() -> Self {
        Self::new(100)
    }
}


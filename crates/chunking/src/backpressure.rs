/// Backpressure controller for the chunking pipeline.
///
/// Signals when downstream consumers cannot keep up with the
/// incoming frame rate.
pub struct BackpressureController {
    max_pending: usize,
    current_pending: usize,
}

impl BackpressureController {
    pub fn new(max_pending: usize) -> Self {
        Self {
            max_pending,
            current_pending: 0,
        }
    }

    pub fn can_accept(&self) -> bool {
        self.current_pending < self.max_pending
    }

    pub fn current_load(&self) -> f64 {
        if self.max_pending == 0 {
            return 1.0;
        }
        self.current_pending as f64 / self.max_pending as f64
    }

    pub fn on_produced(&mut self) {
        self.current_pending = self.current_pending.saturating_add(1);
    }

    pub fn on_consumed(&mut self) {
        self.current_pending = self.current_pending.saturating_sub(1);
    }
}

impl Default for BackpressureController {
    fn default() -> Self {
        Self::new(100)
    }
}


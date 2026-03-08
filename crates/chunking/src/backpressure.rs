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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_values() {
        let bp = BackpressureController::default();
        assert!(bp.can_accept());
        assert_eq!(bp.current_load(), 0.0);
    }

    #[test]
    fn can_accept_when_empty() {
        let bp = BackpressureController::new(10);
        assert!(bp.can_accept());
    }

    #[test]
    fn can_accept_when_full() {
        let mut bp = BackpressureController::new(2);
        bp.on_produced();
        bp.on_produced();
        assert!(!bp.can_accept());
    }

    #[test]
    fn on_consumed_frees_capacity() {
        let mut bp = BackpressureController::new(2);
        bp.on_produced();
        bp.on_produced();
        assert!(!bp.can_accept());
        bp.on_consumed();
        assert!(bp.can_accept());
    }

    #[test]
    fn current_load_calculation() {
        let mut bp = BackpressureController::new(4);
        bp.on_produced();
        assert!((bp.current_load() - 0.25).abs() < f64::EPSILON);
        bp.on_produced();
        assert!((bp.current_load() - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn current_load_zero_max_returns_one() {
        let bp = BackpressureController::new(0);
        assert!((bp.current_load() - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn on_consumed_does_not_underflow() {
        let mut bp = BackpressureController::new(10);
        bp.on_consumed(); // already at 0
        assert_eq!(bp.current_load(), 0.0);
        assert!(bp.can_accept());
    }

    #[test]
    fn on_produced_saturates() {
        let mut bp = BackpressureController::new(2);
        // Produce way more than max — should not panic
        for _ in 0..100 {
            bp.on_produced();
        }
        assert!(!bp.can_accept());
    }

    #[test]
    fn full_load_is_one() {
        let mut bp = BackpressureController::new(5);
        for _ in 0..5 {
            bp.on_produced();
        }
        assert!((bp.current_load() - 1.0).abs() < f64::EPSILON);
    }
}

use std::time::Duration;

/// Reconnection policy with exponential back-off for stream sources.
pub struct Reconnector {
    max_retries: u32,
    current_attempt: u32,
    base_delay: Duration,
    max_delay: Duration,
}

impl Reconnector {
    pub fn new(max_retries: u32, base_delay: Duration, max_delay: Duration) -> Self {
        Self {
            max_retries,
            current_attempt: 0,
            base_delay,
            max_delay,
        }
    }

    pub fn on_failure(&mut self) {
        self.current_attempt += 1;
    }

    pub fn should_retry(&self) -> bool {
        self.current_attempt < self.max_retries
    }

    pub fn next_delay(&self) -> Duration {
        let delay = self.base_delay * 2u32.saturating_pow(self.current_attempt);
        delay.min(self.max_delay)
    }

    pub fn reset(&mut self) {
        self.current_attempt = 0;
    }
}

impl Default for Reconnector {
    fn default() -> Self {
        Self::new(5, Duration::from_secs(1), Duration::from_secs(30))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_values() {
        let r = Reconnector::default();
        assert!(r.should_retry());
        assert_eq!(r.next_delay(), Duration::from_secs(1));
    }

    #[test]
    fn should_retry_within_limit() {
        let r = Reconnector::new(3, Duration::from_millis(100), Duration::from_secs(5));
        assert!(r.should_retry());
    }

    #[test]
    fn should_retry_false_after_max() {
        let mut r = Reconnector::new(2, Duration::from_millis(100), Duration::from_secs(5));
        r.on_failure();
        r.on_failure();
        assert!(!r.should_retry());
    }

    #[test]
    fn exponential_backoff() {
        let mut r = Reconnector::new(10, Duration::from_millis(100), Duration::from_secs(60));
        // attempt 0: 100 * 2^0 = 100ms
        assert_eq!(r.next_delay(), Duration::from_millis(100));
        r.on_failure();
        // attempt 1: 100 * 2^1 = 200ms
        assert_eq!(r.next_delay(), Duration::from_millis(200));
        r.on_failure();
        // attempt 2: 100 * 2^2 = 400ms
        assert_eq!(r.next_delay(), Duration::from_millis(400));
        r.on_failure();
        // attempt 3: 100 * 2^3 = 800ms
        assert_eq!(r.next_delay(), Duration::from_millis(800));
    }

    #[test]
    fn delay_capped_at_max() {
        let mut r = Reconnector::new(20, Duration::from_secs(1), Duration::from_secs(10));
        // After many failures, delay should be capped
        for _ in 0..15 {
            r.on_failure();
        }
        assert_eq!(r.next_delay(), Duration::from_secs(10));
    }

    #[test]
    fn reset_clears_attempt_counter() {
        let mut r = Reconnector::new(3, Duration::from_millis(100), Duration::from_secs(5));
        r.on_failure();
        r.on_failure();
        r.on_failure();
        assert!(!r.should_retry());
        r.reset();
        assert!(r.should_retry());
        assert_eq!(r.next_delay(), Duration::from_millis(100));
    }

    #[test]
    fn single_retry_limit() {
        let mut r = Reconnector::new(1, Duration::from_millis(50), Duration::from_secs(1));
        assert!(r.should_retry());
        r.on_failure();
        assert!(!r.should_retry());
    }

    #[test]
    fn zero_retries_never_should_retry() {
        let r = Reconnector::new(0, Duration::from_millis(50), Duration::from_secs(1));
        assert!(!r.should_retry());
    }
}

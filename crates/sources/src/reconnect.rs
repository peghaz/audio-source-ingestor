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


//! Reconnection logic with exponential back-off.

use std::time::Duration;

/// Reconnection policy with exponential back-off for stream sources.
pub struct Reconnector {
    max_retries: u32,
    current_attempt: u32,
    base_delay: Duration,
    max_delay: Duration,
}

impl Reconnector {
    /// Create a new reconnector.
    pub fn new(max_retries: u32, base_delay: Duration, max_delay: Duration) -> Self {
        Self {
            max_retries,
            current_attempt: 0,
            base_delay,
            max_delay,
        }
    }

    /// Record a failed attempt.
    pub fn on_failure(&mut self) {
        self.current_attempt += 1;
    }

    /// Return `true` if more retries are allowed.
    pub fn should_retry(&self) -> bool {
        self.current_attempt < self.max_retries
    }

    /// Compute the next delay using exponential back-off, capped at `max_delay`.
    pub fn next_delay(&self) -> Duration {
        let delay = self.base_delay * 2u32.saturating_pow(self.current_attempt);
        delay.min(self.max_delay)
    }

    /// Reset the attempt counter after a successful connection.
    pub fn reset(&mut self) {
        self.current_attempt = 0;
    }
}

impl Default for Reconnector {
    fn default() -> Self {
        Self::new(5, Duration::from_secs(1), Duration::from_secs(30))
    }
}


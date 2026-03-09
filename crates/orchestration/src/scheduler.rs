//! Concurrency scheduling for ingestion workers.

/// Task scheduler for managing concurrent ingestion workers (stub).
///
/// In the real implementation this manages a pool of Tokio tasks,
/// enforces concurrency limits, and handles priority scheduling.
pub struct Scheduler {
    max_concurrent: usize,
}

impl Scheduler {
    /// Create a scheduler with the given concurrency limit.
    pub fn new(max_concurrent: usize) -> Self {
        Self { max_concurrent }
    }

    /// Return the maximum number of concurrent workers.
    pub fn max_concurrent(&self) -> usize {
        self.max_concurrent
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new(16)
    }
}

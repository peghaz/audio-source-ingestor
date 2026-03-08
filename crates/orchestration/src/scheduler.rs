/// Task scheduler for managing concurrent ingestion workers (stub).
///
/// In the real implementation this would manage a pool of Tokio tasks,
/// enforce concurrency limits, and handle priority scheduling.
pub struct Scheduler {
    max_concurrent: usize,
}

impl Scheduler {
    pub fn new(max_concurrent: usize) -> Self {
        Self { max_concurrent }
    }

    pub fn max_concurrent(&self) -> usize {
        self.max_concurrent
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new(16)
    }
}

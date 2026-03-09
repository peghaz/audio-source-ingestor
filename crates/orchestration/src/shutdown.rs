//! Graceful shutdown coordination.

use tokio::sync::watch;

/// Coordinates graceful shutdown across all workers and services.
pub struct ShutdownSignal {
    tx: watch::Sender<bool>,
    rx: watch::Receiver<bool>,
}

impl ShutdownSignal {
    /// Create a new shutdown signal (initially not triggered).
    pub fn new() -> Self {
        let (tx, rx) = watch::channel(false);
        Self { tx, rx }
    }

    /// Signal all listeners to shut down.
    pub fn trigger(&self) {
        let _ = self.tx.send(true);
    }

    /// Get a receiver that can be cloned and awaited by workers.
    pub fn subscribe(&self) -> watch::Receiver<bool> {
        self.rx.clone()
    }

    /// Wait until shutdown is signaled.
    pub async fn wait(mut rx: watch::Receiver<bool>) {
        while !*rx.borrow_and_update() {
            if rx.changed().await.is_err() {
                break;
            }
        }
    }
}

impl Default for ShutdownSignal {
    fn default() -> Self {
        Self::new()
    }
}


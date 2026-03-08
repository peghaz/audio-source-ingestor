use tokio::sync::watch;

/// Coordinates graceful shutdown across all workers and services.
pub struct ShutdownSignal {
    tx: watch::Sender<bool>,
    rx: watch::Receiver<bool>,
}

impl ShutdownSignal {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn trigger_signals_shutdown() {
        let signal = ShutdownSignal::new();
        let rx = signal.subscribe();
        assert!(!*rx.borrow());
        signal.trigger();
        assert!(*rx.borrow());
    }

    #[tokio::test]
    async fn subscribe_returns_independent_receiver() {
        let signal = ShutdownSignal::new();
        let rx1 = signal.subscribe();
        let rx2 = signal.subscribe();
        signal.trigger();
        assert!(*rx1.borrow());
        assert!(*rx2.borrow());
    }

    #[tokio::test]
    async fn wait_resolves_after_trigger() {
        let signal = ShutdownSignal::new();
        let rx = signal.subscribe();

        let handle = tokio::spawn(async move {
            ShutdownSignal::wait(rx).await;
        });

        // Give the spawned task a moment to start waiting
        tokio::task::yield_now().await;
        signal.trigger();

        // wait() should complete
        tokio::time::timeout(std::time::Duration::from_secs(1), handle)
            .await
            .expect("wait() should have resolved")
            .expect("task should not panic");
    }

    #[tokio::test]
    async fn wait_resolves_immediately_if_already_triggered() {
        let signal = ShutdownSignal::new();
        signal.trigger();
        let rx = signal.subscribe();

        // Should resolve immediately since already signaled
        tokio::time::timeout(
            std::time::Duration::from_millis(50),
            ShutdownSignal::wait(rx),
        )
        .await
        .expect("wait() should resolve immediately when already triggered");
    }

    #[test]
    fn default_impl() {
        let signal = ShutdownSignal::default();
        let rx = signal.subscribe();
        assert!(!*rx.borrow());
    }
}

//! Single ingestion session lifecycle.

use domain::{SessionId, SessionState, SessionStatus, SourceSpec};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::worker::IngestionWorker;
use pipeline::ProcessingPipeline;

static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Represents a single ingestion session with its source and lifecycle state.
pub struct IngestionSession {
    id: SessionId,
    spec: SourceSpec,
    state: SessionState,
    error_message: Option<String>,
    shutdown_tx: Option<watch::Sender<bool>>,
    worker_handle: Option<JoinHandle<()>>,
}

impl IngestionSession {
    /// Create a new session for the given source specification.
    ///
    /// Assigns a unique auto-incrementing ID and sets state to [`SessionState::Created`].
    pub fn new(spec: SourceSpec) -> Self {
        let seq = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Self {
            id: SessionId::new(format!("session-{seq}")),
            spec,
            state: SessionState::Created,
            error_message: None,
            shutdown_tx: None,
            worker_handle: None,
        }
    }

    /// Return the session identifier.
    pub fn id(&self) -> &SessionId {
        &self.id
    }

    /// Return the current lifecycle state.
    pub fn state(&self) -> SessionState {
        self.state
    }

    /// Return the source specification.
    pub fn spec(&self) -> &SourceSpec {
        &self.spec
    }

    /// Start the session by spawning an ingestion worker with the given pipeline.
    pub fn start(&mut self, pipeline: ProcessingPipeline, chunk_duration_ms: u64) {
        self.state = SessionState::Starting;

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let session_id = self.id.to_string();
        let session_id_log = session_id.clone();
        let spec = self.spec.clone();

        let worker = IngestionWorker::new(
            spec,
            session_id,
            chunk_duration_ms,
            pipeline,
            shutdown_rx,
        );

        let handle = tokio::spawn(async move {
            match worker.run().await {
                Ok(()) => {
                    tracing::info!(session_id = %session_id_log, "worker finished");
                }
                Err(e) => {
                    tracing::error!(session_id = %session_id_log, error = %e, "worker failed");
                }
            }
        });

        self.shutdown_tx = Some(shutdown_tx);
        self.worker_handle = Some(handle);
        self.state = SessionState::Running;
        tracing::info!(session_id = %self.id, "session started");
    }

    /// Stop the session by signaling the worker to shut down.
    pub fn stop(&mut self) {
        self.state = SessionState::Stopping;
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(true);
        }
        self.state = SessionState::Stopped;
        tracing::info!(session_id = %self.id, "session stopped");
    }

    /// Mark the session as [`SessionState::Failed`] with a reason.
    pub fn fail(&mut self, reason: String) {
        self.state = SessionState::Failed;
        self.error_message = Some(reason);
    }

    /// Build a [`SessionStatus`] snapshot.
    pub fn status(&self) -> SessionStatus {
        SessionStatus {
            session_id: self.id.clone(),
            state: self.state,
            source_summary: format!("{:?}", self.spec.source_type()),
            error_message: self.error_message.clone(),
        }
    }
}


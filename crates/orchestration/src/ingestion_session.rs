//! Single ingestion session lifecycle.

use domain::{SessionId, SessionState, SessionStatus, SourceSpec};

static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Represents a single ingestion session with its source and lifecycle state.
pub struct IngestionSession {
    id: SessionId,
    spec: SourceSpec,
    state: SessionState,
    error_message: Option<String>,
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

    /// Transition the session to [`SessionState::Running`].
    pub fn start(&mut self) {
        self.state = SessionState::Starting;
        // In a real implementation, this would spawn an IngestionWorker on Tokio.
        self.state = SessionState::Running;
        tracing::info!(session_id = %self.id, "session started");
    }

    /// Transition the session to [`SessionState::Stopped`].
    pub fn stop(&mut self) {
        self.state = SessionState::Stopping;
        // In a real implementation, this would signal the worker to shut down.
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


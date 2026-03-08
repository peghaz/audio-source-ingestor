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
    pub fn new(spec: SourceSpec) -> Self {
        let seq = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Self {
            id: SessionId::new(format!("session-{seq}")),
            spec,
            state: SessionState::Created,
            error_message: None,
        }
    }

    pub fn id(&self) -> &SessionId {
        &self.id
    }

    pub fn state(&self) -> SessionState {
        self.state
    }

    pub fn spec(&self) -> &SourceSpec {
        &self.spec
    }

    pub fn start(&mut self) {
        self.state = SessionState::Starting;
        // In a real implementation, this would spawn an IngestionWorker on Tokio.
        self.state = SessionState::Running;
        tracing::info!(session_id = %self.id, "session started");
    }

    pub fn stop(&mut self) {
        self.state = SessionState::Stopping;
        // In a real implementation, this would signal the worker to shut down.
        self.state = SessionState::Stopped;
        tracing::info!(session_id = %self.id, "session stopped");
    }

    pub fn fail(&mut self, reason: String) {
        self.state = SessionState::Failed;
        self.error_message = Some(reason);
    }

    pub fn status(&self) -> SessionStatus {
        SessionStatus {
            session_id: self.id.clone(),
            state: self.state,
            source_summary: format!("{:?}", self.spec.source_type()),
            error_message: self.error_message.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file_spec() -> SourceSpec {
        SourceSpec::File {
            source_id: "test".into(),
            path: "/audio.wav".into(),
        }
    }

    #[test]
    fn new_session_is_created() {
        let session = IngestionSession::new(file_spec());
        assert_eq!(session.state(), SessionState::Created);
    }

    #[test]
    fn new_session_has_unique_id() {
        let s1 = IngestionSession::new(file_spec());
        let s2 = IngestionSession::new(file_spec());
        assert_ne!(s1.id(), s2.id());
    }

    #[test]
    fn id_has_session_prefix() {
        let session = IngestionSession::new(file_spec());
        assert!(session.id().as_str().starts_with("session-"));
    }

    #[test]
    fn start_transitions_to_running() {
        let mut session = IngestionSession::new(file_spec());
        session.start();
        assert_eq!(session.state(), SessionState::Running);
    }

    #[test]
    fn stop_transitions_to_stopped() {
        let mut session = IngestionSession::new(file_spec());
        session.start();
        session.stop();
        assert_eq!(session.state(), SessionState::Stopped);
    }

    #[test]
    fn fail_transitions_to_failed_with_message() {
        let mut session = IngestionSession::new(file_spec());
        session.fail("connection timeout".into());
        assert_eq!(session.state(), SessionState::Failed);
        let status = session.status();
        assert_eq!(status.error_message.as_deref(), Some("connection timeout"));
    }

    #[test]
    fn status_reflects_current_state() {
        let mut session = IngestionSession::new(file_spec());
        let status = session.status();
        assert_eq!(status.state, SessionState::Created);
        assert!(status.error_message.is_none());
        assert_eq!(status.session_id, *session.id());

        session.start();
        let status = session.status();
        assert_eq!(status.state, SessionState::Running);
    }

    #[test]
    fn status_source_summary_contains_type() {
        let session = IngestionSession::new(file_spec());
        let status = session.status();
        assert!(status.source_summary.contains("File"));
    }

    #[test]
    fn spec_returns_original_spec() {
        let session = IngestionSession::new(file_spec());
        assert_eq!(session.spec().source_id(), "test");
    }
}

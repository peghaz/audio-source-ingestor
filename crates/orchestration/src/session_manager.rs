use std::collections::HashMap;

use domain::{SessionId, SessionStatus, SourceSpec};

use crate::ingestion_session::IngestionSession;

/// Manages the lifecycle of all ingestion sessions.
pub struct SessionManager {
    sessions: HashMap<SessionId, IngestionSession>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
        }
    }

    pub fn create_session(&mut self, spec: SourceSpec) -> SessionId {
        let session = IngestionSession::new(spec);
        let id = session.id().clone();
        self.sessions.insert(id.clone(), session);
        id
    }

    pub fn start(&mut self, session_id: &SessionId) -> anyhow::Result<()> {
        let session = self
            .sessions
            .get_mut(session_id)
            .ok_or_else(|| anyhow::anyhow!("session not found: {session_id}"))?;
        session.start();
        Ok(())
    }

    pub fn stop(&mut self, session_id: &SessionId) -> anyhow::Result<()> {
        let session = self
            .sessions
            .get_mut(session_id)
            .ok_or_else(|| anyhow::anyhow!("session not found: {session_id}"))?;
        session.stop();
        Ok(())
    }

    pub fn status(&self, session_id: &SessionId) -> Option<SessionStatus> {
        self.sessions.get(session_id).map(|s| s.status())
    }

    pub fn list_sessions(&self) -> Vec<SessionStatus> {
        self.sessions.values().map(|s| s.status()).collect()
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::SessionState;

    fn file_spec(id: &str) -> SourceSpec {
        SourceSpec::File {
            source_id: id.into(),
            path: "/test.wav".into(),
        }
    }

    #[test]
    fn create_session_returns_id() {
        let mut mgr = SessionManager::new();
        let id = mgr.create_session(file_spec("f1"));
        assert!(id.as_str().starts_with("session-"));
    }

    #[test]
    fn create_multiple_sessions_gives_unique_ids() {
        let mut mgr = SessionManager::new();
        let id1 = mgr.create_session(file_spec("f1"));
        let id2 = mgr.create_session(file_spec("f2"));
        let id3 = mgr.create_session(file_spec("f3"));
        assert_ne!(id1, id2);
        assert_ne!(id2, id3);
    }

    #[test]
    fn start_existing_session_succeeds() {
        let mut mgr = SessionManager::new();
        let id = mgr.create_session(file_spec("f1"));
        assert!(mgr.start(&id).is_ok());
    }

    #[test]
    fn start_nonexistent_session_returns_error() {
        let mut mgr = SessionManager::new();
        let bogus = SessionId::new("nonexistent");
        assert!(mgr.start(&bogus).is_err());
    }

    #[test]
    fn stop_existing_session_succeeds() {
        let mut mgr = SessionManager::new();
        let id = mgr.create_session(file_spec("f1"));
        mgr.start(&id).unwrap();
        assert!(mgr.stop(&id).is_ok());
    }

    #[test]
    fn stop_nonexistent_session_returns_error() {
        let mut mgr = SessionManager::new();
        let bogus = SessionId::new("ghost");
        assert!(mgr.stop(&bogus).is_err());
    }

    #[test]
    fn status_existing_session() {
        let mut mgr = SessionManager::new();
        let id = mgr.create_session(file_spec("f1"));
        let status = mgr.status(&id).unwrap();
        assert_eq!(status.state, SessionState::Created);
        assert!(status.error_message.is_none());
    }

    #[test]
    fn status_after_start() {
        let mut mgr = SessionManager::new();
        let id = mgr.create_session(file_spec("f1"));
        mgr.start(&id).unwrap();
        let status = mgr.status(&id).unwrap();
        assert_eq!(status.state, SessionState::Running);
    }

    #[test]
    fn status_after_stop() {
        let mut mgr = SessionManager::new();
        let id = mgr.create_session(file_spec("f1"));
        mgr.start(&id).unwrap();
        mgr.stop(&id).unwrap();
        let status = mgr.status(&id).unwrap();
        assert_eq!(status.state, SessionState::Stopped);
    }

    #[test]
    fn status_nonexistent_returns_none() {
        let mgr = SessionManager::new();
        let bogus = SessionId::new("nope");
        assert!(mgr.status(&bogus).is_none());
    }

    #[test]
    fn list_sessions_empty() {
        let mgr = SessionManager::new();
        assert!(mgr.list_sessions().is_empty());
    }

    #[test]
    fn list_sessions_returns_all() {
        let mut mgr = SessionManager::new();
        mgr.create_session(file_spec("f1"));
        mgr.create_session(file_spec("f2"));
        mgr.create_session(file_spec("f3"));
        assert_eq!(mgr.list_sessions().len(), 3);
    }

    #[test]
    fn default_impl() {
        let mgr = SessionManager::default();
        assert!(mgr.list_sessions().is_empty());
    }
}

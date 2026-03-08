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


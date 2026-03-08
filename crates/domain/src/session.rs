use serde::{Deserialize, Serialize};

use crate::ids::SessionId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SessionState {
    Created,
    Starting,
    Running,
    Stopping,
    Stopped,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionStatus {
    pub session_id: SessionId,
    pub state: SessionState,
    pub source_summary: String,
    pub error_message: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_state_serde_roundtrip() {
        for state in [
            SessionState::Created,
            SessionState::Starting,
            SessionState::Running,
            SessionState::Stopping,
            SessionState::Stopped,
            SessionState::Failed,
        ] {
            let json = serde_json::to_string(&state).unwrap();
            let back: SessionState = serde_json::from_str(&json).unwrap();
            assert_eq!(state, back);
        }
    }

    #[test]
    fn session_state_screaming_snake_case() {
        let json = serde_json::to_string(&SessionState::Running).unwrap();
        assert_eq!(json, "\"RUNNING\"");
    }

    #[test]
    fn session_status_serde_roundtrip() {
        let status = SessionStatus {
            session_id: SessionId::new("s-1"),
            state: SessionState::Running,
            source_summary: "File".into(),
            error_message: None,
        };
        let json = serde_json::to_string(&status).unwrap();
        let back: SessionStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(back.session_id, SessionId::new("s-1"));
        assert_eq!(back.state, SessionState::Running);
        assert!(back.error_message.is_none());
    }

    #[test]
    fn session_status_with_error() {
        let status = SessionStatus {
            session_id: SessionId::new("s-2"),
            state: SessionState::Failed,
            source_summary: "Rtsp".into(),
            error_message: Some("connection refused".into()),
        };
        let json = serde_json::to_string(&status).unwrap();
        let back: SessionStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(back.error_message.as_deref(), Some("connection refused"));
    }
}

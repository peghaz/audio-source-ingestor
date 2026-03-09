//! Session lifecycle types.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::ids::SessionId;

/// State machine for an ingestion session.
///
/// Transitions: `Created → Starting → Running → Stopping → Stopped`.
/// Any state may transition to `Failed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SessionState {
    /// Session has been created but not yet started.
    Created,
    /// Session is initializing its worker.
    Starting,
    /// Session is actively ingesting audio.
    Running,
    /// Session is shutting down gracefully.
    Stopping,
    /// Session has been stopped.
    Stopped,
    /// Session encountered an unrecoverable error.
    Failed,
}

/// Snapshot of a session's current status.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionStatus {
    /// The session identifier.
    pub session_id: SessionId,
    /// Current lifecycle state.
    pub state: SessionState,
    /// Human-readable description of the source type.
    pub source_summary: String,
    /// Error details, populated only when `state` is [`SessionState::Failed`].
    pub error_message: Option<String>,
}


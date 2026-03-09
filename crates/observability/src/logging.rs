//! Structured logging helpers.

/// Structured logging helpers (stub).
///
/// Provides convenience functions that layer on top of `tracing`
/// with project-specific conventions (session IDs, chunk IDs, etc.).
pub fn log_session_event(session_id: &str, event: &str) {
    tracing::info!(session_id = %session_id, event = %event, "session event");
}

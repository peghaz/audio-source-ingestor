//! Data transfer objects for API request and response bodies.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use domain::{SessionState, SourceSpec};

/// Request body for `POST /sources`.
#[derive(Debug, Deserialize, ToSchema)]
pub struct SubmitSourceRequest {
    /// The source specification describing where to ingest audio from.
    pub spec: SourceSpec,
}

/// Response body for `POST /sources`.
#[derive(Debug, Serialize, ToSchema)]
pub struct SubmitSourceResponse {
    /// ID of the newly created ingestion session.
    pub session_id: String,
}

/// Path parameter for session endpoints.
#[derive(Debug, Deserialize)]
pub struct SessionIdPath {
    /// Session identifier.
    pub session_id: String,
}

/// Response body for `GET /sessions/{id}`.
#[derive(Debug, Serialize, ToSchema)]
pub struct SessionStatusResponse {
    /// Session identifier.
    pub session_id: String,
    /// Current lifecycle state.
    pub state: SessionState,
    /// Human-readable source description.
    pub source_summary: String,
    /// Error details (only when state is `FAILED`).
    pub error_message: Option<String>,
}

/// Response body for `GET /health`.
#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    /// Health status string (e.g. `"ok"`).
    pub status: &'static str,
}

/// Generic error response body.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponse {
    /// Human-readable error message.
    pub error: String,
}

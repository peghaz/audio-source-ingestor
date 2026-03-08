use serde::{Deserialize, Serialize};

use domain::{SessionState, SourceSpec};

#[derive(Debug, Deserialize)]
pub struct SubmitSourceRequest {
    pub spec: SourceSpec,
}

#[derive(Debug, Serialize)]
pub struct SubmitSourceResponse {
    pub session_id: String,
}

#[derive(Debug, Deserialize)]
pub struct SessionIdPath {
    pub session_id: String,
}

#[derive(Debug, Serialize)]
pub struct SessionStatusResponse {
    pub session_id: String,
    pub state: SessionState,
    pub source_summary: String,
    pub error_message: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

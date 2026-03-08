use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use domain::{SessionState, SourceSpec};

#[derive(Debug, Deserialize, ToSchema)]
pub struct SubmitSourceRequest {
    pub spec: SourceSpec,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SubmitSourceResponse {
    pub session_id: String,
}

#[derive(Debug, Deserialize)]
pub struct SessionIdPath {
    pub session_id: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SessionStatusResponse {
    pub session_id: String,
    pub state: SessionState,
    pub source_summary: String,
    pub error_message: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: &'static str,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponse {
    pub error: String,
}

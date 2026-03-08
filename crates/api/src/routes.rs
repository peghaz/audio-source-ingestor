use axum::routing::{get, post};
use axum::{Json, Router};

use crate::dto::HealthResponse;
use crate::handlers::{
    SharedState, get_session_status, start_session, stop_session, submit_source,
};

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

pub fn build_router(state: SharedState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/sources", post(submit_source))
        .route("/sessions/{session_id}/start", post(start_session))
        .route("/sessions/{session_id}/stop", post(stop_session))
        .route("/sessions/{session_id}", get(get_session_status))
        .with_state(state)
}


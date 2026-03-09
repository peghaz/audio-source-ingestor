//! Axum handler functions for the audio processing API.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use tokio::sync::Mutex;

use domain::SessionId;
use orchestration::SessionManager;

use crate::dto::{SessionStatusResponse, SubmitSourceRequest, SubmitSourceResponse};

/// Shared application state passed to every handler via Axum's `State` extractor.
pub type SharedState = Arc<Mutex<SessionManager>>;

#[utoipa::path(
    post,
    path = "/sources",
    request_body = SubmitSourceRequest,
    responses(
        (status = 201, description = "Source submitted, session created", body = SubmitSourceResponse)
    ),
    tag = "sources"
)]
/// Submit a new audio source and create an ingestion session.
pub async fn submit_source(
    State(mgr): State<SharedState>,
    Json(req): Json<SubmitSourceRequest>,
) -> (StatusCode, Json<SubmitSourceResponse>) {
    let mut mgr = mgr.lock().await;
    let id = mgr.create_session(req.spec);
    (
        StatusCode::CREATED,
        Json(SubmitSourceResponse {
            session_id: id.as_str().to_string(),
        }),
    )
}

#[utoipa::path(
    post,
    path = "/sessions/{session_id}/start",
    params(
        ("session_id" = String, Path, description = "Session identifier")
    ),
    responses(
        (status = 200, description = "Session started"),
        (status = 404, description = "Session not found")
    ),
    tag = "sessions"
)]
/// Start an existing ingestion session.
pub async fn start_session(
    State(mgr): State<SharedState>,
    Path(session_id): Path<String>,
) -> StatusCode {
    let mut mgr = mgr.lock().await;
    let id = SessionId::new(session_id);
    match mgr.start(&id) {
        Ok(()) => StatusCode::OK,
        Err(_) => StatusCode::NOT_FOUND,
    }
}

#[utoipa::path(
    post,
    path = "/sessions/{session_id}/stop",
    params(
        ("session_id" = String, Path, description = "Session identifier")
    ),
    responses(
        (status = 200, description = "Session stopped"),
        (status = 404, description = "Session not found")
    ),
    tag = "sessions"
)]
/// Stop a running ingestion session.
pub async fn stop_session(
    State(mgr): State<SharedState>,
    Path(session_id): Path<String>,
) -> StatusCode {
    let mut mgr = mgr.lock().await;
    let id = SessionId::new(session_id);
    match mgr.stop(&id) {
        Ok(()) => StatusCode::OK,
        Err(_) => StatusCode::NOT_FOUND,
    }
}

#[utoipa::path(
    get,
    path = "/sessions/{session_id}",
    params(
        ("session_id" = String, Path, description = "Session identifier")
    ),
    responses(
        (status = 200, description = "Session status", body = SessionStatusResponse),
        (status = 404, description = "Session not found")
    ),
    tag = "sessions"
)]
/// Query the current status of an ingestion session.
pub async fn get_session_status(
    State(mgr): State<SharedState>,
    Path(session_id): Path<String>,
) -> axum::response::Result<Json<SessionStatusResponse>> {
    let mgr = mgr.lock().await;
    let id = SessionId::new(session_id);
    match mgr.status(&id) {
        Some(status) => Ok(Json(SessionStatusResponse {
            session_id: status.session_id.as_str().to_string(),
            state: status.state,
            source_summary: status.source_summary,
            error_message: status.error_message,
        })),
        None => Err(StatusCode::NOT_FOUND.into()),
    }
}

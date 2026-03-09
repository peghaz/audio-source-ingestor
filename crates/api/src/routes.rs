//! Router construction and OpenAPI specification.

use axum::routing::{get, post};
use axum::{Json, Router};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::dto::HealthResponse;
use crate::handlers::{
    SharedState, get_session_status, start_session, stop_session, submit_source,
};

#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Service is healthy", body = HealthResponse)
    ),
    tag = "health"
)]
async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

#[derive(OpenApi)]
#[openapi(
    paths(
        health,
        crate::handlers::submit_source,
        crate::handlers::start_session,
        crate::handlers::stop_session,
        crate::handlers::get_session_status,
    ),
    components(schemas(
        crate::dto::HealthResponse,
        crate::dto::SubmitSourceRequest,
        crate::dto::SubmitSourceResponse,
        crate::dto::SessionStatusResponse,
        crate::dto::ErrorResponse,
        domain::SourceSpec,
        domain::SourceType,
        domain::SessionState,
    )),
    tags(
        (name = "health", description = "Health check"),
        (name = "sources", description = "Audio source management"),
        (name = "sessions", description = "Ingestion session lifecycle"),
    )
)]
struct ApiDoc;

/// Build the Axum [`Router`] with all routes, shared state, and Swagger UI.
pub fn build_router(state: SharedState) -> Router {
    Router::new()
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .route("/health", get(health))
        .route("/sources", post(submit_source))
        .route("/sessions/{session_id}/start", post(start_session))
        .route("/sessions/{session_id}/stop", post(stop_session))
        .route("/sessions/{session_id}", get(get_session_status))
        .with_state(state)
}


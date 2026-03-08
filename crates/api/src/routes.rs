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

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use orchestration::SessionManager;
    use std::sync::Arc;
    use tokio::sync::Mutex;
    use tower::ServiceExt;

    fn test_state() -> SharedState {
        Arc::new(Mutex::new(SessionManager::new()))
    }

    async fn body_to_json(body: Body) -> serde_json::Value {
        let bytes = body.collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn health_returns_ok() {
        let app = build_router(test_state());
        let req = Request::builder()
            .uri("/health")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let json = body_to_json(resp.into_body()).await;
        assert_eq!(json["status"], "ok");
    }

    #[tokio::test]
    async fn submit_source_returns_created() {
        let app = build_router(test_state());
        let body = serde_json::json!({
            "spec": {
                "type": "file",
                "source_id": "f1",
                "path": "/test.wav"
            }
        });
        let req = Request::builder()
            .method("POST")
            .uri("/sources")
            .header("content-type", "application/json")
            .body(Body::from(serde_json::to_vec(&body).unwrap()))
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::CREATED);
        let json = body_to_json(resp.into_body()).await;
        assert!(json["session_id"].as_str().unwrap().starts_with("session-"));
    }

    #[tokio::test]
    async fn start_session_succeeds() {
        let state = test_state();
        // First create a session
        let session_id = {
            let mut mgr = state.lock().await;
            let spec = domain::SourceSpec::File {
                source_id: "f1".into(),
                path: "/test.wav".into(),
            };
            mgr.create_session(spec)
        };

        let app = build_router(state);
        let req = Request::builder()
            .method("POST")
            .uri(format!("/sessions/{}/start", session_id.as_str()))
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn start_nonexistent_session_returns_404() {
        let app = build_router(test_state());
        let req = Request::builder()
            .method("POST")
            .uri("/sessions/nonexistent/start")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn stop_session_succeeds() {
        let state = test_state();
        let session_id = {
            let mut mgr = state.lock().await;
            let spec = domain::SourceSpec::File {
                source_id: "f1".into(),
                path: "/test.wav".into(),
            };
            let id = mgr.create_session(spec);
            mgr.start(&id).unwrap();
            id
        };

        let app = build_router(state);
        let req = Request::builder()
            .method("POST")
            .uri(format!("/sessions/{}/stop", session_id.as_str()))
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn stop_nonexistent_session_returns_404() {
        let app = build_router(test_state());
        let req = Request::builder()
            .method("POST")
            .uri("/sessions/ghost/stop")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn get_session_status_returns_state() {
        let state = test_state();
        let session_id = {
            let mut mgr = state.lock().await;
            let spec = domain::SourceSpec::File {
                source_id: "f1".into(),
                path: "/test.wav".into(),
            };
            let id = mgr.create_session(spec);
            mgr.start(&id).unwrap();
            id
        };

        let app = build_router(state);
        let req = Request::builder()
            .uri(format!("/sessions/{}", session_id.as_str()))
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let json = body_to_json(resp.into_body()).await;
        assert_eq!(json["state"], "RUNNING");
        assert_eq!(json["session_id"], session_id.as_str());
    }

    #[tokio::test]
    async fn get_nonexistent_session_returns_404() {
        let app = build_router(test_state());
        let req = Request::builder()
            .uri("/sessions/missing-id")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn full_lifecycle() {
        let state = test_state();

        // 1. Submit source
        let app = build_router(Arc::clone(&state));
        let body = serde_json::json!({
            "spec": {
                "type": "rtsp",
                "source_id": "cam1",
                "url": "rtsp://camera.local/live"
            }
        });
        let req = Request::builder()
            .method("POST")
            .uri("/sources")
            .header("content-type", "application/json")
            .body(Body::from(serde_json::to_vec(&body).unwrap()))
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::CREATED);
        let json = body_to_json(resp.into_body()).await;
        let session_id = json["session_id"].as_str().unwrap().to_string();

        // 2. Start session
        let app = build_router(Arc::clone(&state));
        let req = Request::builder()
            .method("POST")
            .uri(format!("/sessions/{session_id}/start"))
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        // 3. Check status
        let app = build_router(Arc::clone(&state));
        let req = Request::builder()
            .uri(format!("/sessions/{session_id}"))
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let json = body_to_json(resp.into_body()).await;
        assert_eq!(json["state"], "RUNNING");

        // 4. Stop session
        let app = build_router(Arc::clone(&state));
        let req = Request::builder()
            .method("POST")
            .uri(format!("/sessions/{session_id}/stop"))
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        // 5. Verify stopped
        let app = build_router(state);
        let req = Request::builder()
            .uri(format!("/sessions/{session_id}"))
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        let json = body_to_json(resp.into_body()).await;
        assert_eq!(json["state"], "STOPPED");
    }
}

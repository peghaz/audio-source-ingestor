//! HTTP API for the audio processing platform.
//!
//! Built on [Axum](https://docs.rs/axum) with OpenAPI documentation
//! served via Swagger UI at `/docs`.
//!
//! # Endpoints
//!
//! | Method | Path | Description |
//! |--------|------|-------------|
//! | `GET`  | `/health` | Health check |
//! | `POST` | `/sources` | Submit a new audio source |
//! | `POST` | `/sessions/{id}/start` | Start an ingestion session |
//! | `POST` | `/sessions/{id}/stop` | Stop an ingestion session |
//! | `GET`  | `/sessions/{id}` | Query session status |

pub mod dto;
pub mod error_mapping;
pub mod handlers;
pub mod routes;

pub use handlers::SharedState;
pub use routes::build_router;

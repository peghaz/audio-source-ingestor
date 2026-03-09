//! Dependency injection composition root.

use std::sync::Arc;

use orchestration::{PipelineConfig, SessionManager};
use tokio::sync::Mutex;

/// Wire up all dependencies (DI composition root).
///
/// Reads Kafka configuration from environment variables and creates
/// a session manager that will wire each session's pipeline with
/// the Kafka ASR producer.
pub fn create_shared_state(chunk_duration_ms: u64) -> api::SharedState {
    let kafka_brokers =
        std::env::var("KAFKA_BROKERS").unwrap_or_else(|_| "localhost:9092".into());
    let kafka_topic =
        std::env::var("KAFKA_ASR_TOPIC").unwrap_or_else(|_| "asr-audio-chunks".into());
    let chunk_duration_ms = std::env::var("CHUNK_DURATION_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(chunk_duration_ms);

    tracing::info!(
        kafka_brokers = %kafka_brokers,
        kafka_topic = %kafka_topic,
        chunk_duration_ms,
        "pipeline config loaded"
    );

    let config = PipelineConfig {
        kafka_brokers,
        kafka_topic,
        chunk_duration_ms,
    };

    Arc::new(Mutex::new(SessionManager::with_config(config)))
}

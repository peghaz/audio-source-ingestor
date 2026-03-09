//! Central session registry.

use std::collections::HashMap;

use domain::{SessionId, SessionStatus, SourceSpec};
use pipeline::{KafkaAsrProducer, LoggingConsumer, ProcessingPipeline};

use crate::ingestion_session::IngestionSession;

/// Configuration for the session manager's pipeline wiring.
#[derive(Clone)]
pub struct PipelineConfig {
    /// Kafka broker addresses.
    pub kafka_brokers: String,
    /// Kafka topic for ASR chunks.
    pub kafka_topic: String,
    /// Target chunk duration in milliseconds.
    pub chunk_duration_ms: u64,
}

/// Manages the lifecycle of all ingestion sessions.
pub struct SessionManager {
    sessions: HashMap<SessionId, IngestionSession>,
    pipeline_config: Option<PipelineConfig>,
}

impl SessionManager {
    /// Create an empty session manager.
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
            pipeline_config: None,
        }
    }

    /// Create a session manager with pipeline configuration for Kafka dispatch.
    pub fn with_config(config: PipelineConfig) -> Self {
        Self {
            sessions: HashMap::new(),
            pipeline_config: Some(config),
        }
    }

    /// Create a new session for the given spec and return its ID.
    pub fn create_session(&mut self, spec: SourceSpec) -> SessionId {
        let session = IngestionSession::new(spec);
        let id = session.id().clone();
        self.sessions.insert(id.clone(), session);
        id
    }

    /// Start the session identified by `session_id`.
    ///
    /// This spawns a Tokio task that runs the ffmpeg → chunk → Kafka pipeline.
    /// When no [`PipelineConfig`] is set, the session starts with an empty
    /// pipeline (useful for testing state transitions).
    pub fn start(&mut self, session_id: &SessionId) -> anyhow::Result<()> {
        let (pipeline, chunk_duration_ms) = if let Some(config) = &self.pipeline_config {
            // Build the processing pipeline with Kafka + logging consumers
            let kafka_producer =
                KafkaAsrProducer::new(&config.kafka_brokers, &config.kafka_topic)
                    .map_err(|e| anyhow::anyhow!("kafka producer init: {e}"))?;

            let pipeline = ProcessingPipeline::new(vec![
                Box::new(kafka_producer),
                Box::new(LoggingConsumer),
            ]);
            (pipeline, config.chunk_duration_ms)
        } else {
            // No config — start with an empty pipeline (no consumers).
            (ProcessingPipeline::new(vec![]), 5000)
        };

        let session = self
            .sessions
            .get_mut(session_id)
            .ok_or_else(|| anyhow::anyhow!("session not found: {session_id}"))?;

        session.start(pipeline, chunk_duration_ms);
        Ok(())
    }

    /// Stop the session identified by `session_id`.
    pub fn stop(&mut self, session_id: &SessionId) -> anyhow::Result<()> {
        let session = self
            .sessions
            .get_mut(session_id)
            .ok_or_else(|| anyhow::anyhow!("session not found: {session_id}"))?;
        session.stop();
        Ok(())
    }

    /// Return the status of a single session, or `None` if not found.
    pub fn status(&self, session_id: &SessionId) -> Option<SessionStatus> {
        self.sessions.get(session_id).map(|s| s.status())
    }

    /// List the status of every active session.
    pub fn list_sessions(&self) -> Vec<SessionStatus> {
        self.sessions.values().map(|s| s.status()).collect()
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}


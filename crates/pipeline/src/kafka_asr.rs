//! Kafka-based ASR consumer that publishes [`AudioChunk`]s for external
//! speech-recognition services (e.g. Python + Whisper).
//!
//! Each Kafka message is structured as:
//!
//! | Part | Content |
//! |------|---------|
//! | **Key** | `session_id` (UTF-8) — used for partition routing |
//! | **Value** | Raw PCM bytes (`AudioChunk.samples`) |
//! | **Headers** | JSON-encoded metadata (see [`ChunkMetadata`]) |
//!
//! This layout lets the Python consumer decode metadata from headers, read
//! raw PCM directly from the value, and rely on Kafka's key-based
//! partitioning to keep a session's chunks in-order.

use rdkafka::config::ClientConfig;
use rdkafka::message::{Header, OwnedHeaders};
use rdkafka::producer::{FutureProducer, FutureRecord};
use serde::Serialize;
use std::time::Duration;

use domain::AudioChunk;

use crate::consumer::{AudioChunkConsumer, PipelineError, Result};

/// JSON metadata attached as Kafka headers alongside each PCM payload.
///
/// The Python consumer can deserialize this to reconstruct timing,
/// format, and session context without parsing the binary value.
#[derive(Debug, Serialize)]
pub struct ChunkMetadata {
    /// Unique chunk identifier.
    pub chunk_id: String,
    /// Session that produced this chunk.
    pub session_id: String,
    /// URI or path of the audio source.
    pub source_uri: String,
    /// Sample rate in Hz (e.g. 16000).
    pub sample_rate: u32,
    /// Number of audio channels (e.g. 1 for mono).
    pub channels: u16,
    /// PCM sample format (e.g. `"s16le"`).
    pub sample_format: String,
    /// Chunk start timestamp relative to stream start (ms).
    pub start_time_ms: u64,
    /// Chunk end timestamp relative to stream start (ms).
    pub end_time_ms: u64,
    /// Chunk duration in milliseconds.
    pub duration_ms: u64,
    /// Monotonically increasing sequence number within the session.
    pub sequence_no: u64,
    /// Size of the raw PCM payload in bytes.
    pub payload_bytes: usize,
}

impl From<&AudioChunk> for ChunkMetadata {
    fn from(chunk: &AudioChunk) -> Self {
        Self {
            chunk_id: chunk.chunk_id.clone(),
            session_id: chunk.session_id.clone(),
            source_uri: chunk.source_uri.clone(),
            sample_rate: chunk.sample_rate,
            channels: chunk.channels,
            sample_format: chunk.sample_format.clone(),
            start_time_ms: chunk.start_time_ms,
            end_time_ms: chunk.end_time_ms,
            duration_ms: chunk.end_time_ms.saturating_sub(chunk.start_time_ms),
            sequence_no: chunk.sequence_no,
            payload_bytes: chunk.samples.len(),
        }
    }
}

/// Publishes audio chunks to a Kafka topic for consumption by an external
/// ASR service.
///
/// # Message layout
///
/// - **Key**: `session_id` — ensures all chunks from one session land on
///   the same partition, preserving ordering.
/// - **Value**: raw PCM sample bytes.
/// - **Headers**: a single `chunk_metadata` header containing a JSON-serialized
///   [`ChunkMetadata`] struct.
pub struct KafkaAsrProducer {
    producer: FutureProducer,
    topic: String,
}

impl KafkaAsrProducer {
    /// Create a new Kafka ASR producer.
    ///
    /// # Arguments
    ///
    /// * `brokers` — Comma-separated list of Kafka broker addresses
    ///   (e.g. `"localhost:9092"`).
    /// * `topic` — Kafka topic to publish to (e.g. `"asr-audio-chunks"`).
    pub fn new(brokers: &str, topic: &str) -> Result<Self> {
        let producer: FutureProducer = ClientConfig::new()
            .set("bootstrap.servers", brokers)
            .set("message.timeout.ms", "10000")
            .set("queue.buffering.max.messages", "100000")
            .set("compression.type", "lz4")
            .create()
            .map_err(|e| PipelineError::Consumer(format!("kafka producer init failed: {e}")))?;

        tracing::info!(brokers, topic, "kafka ASR producer initialised");

        Ok(Self {
            producer,
            topic: topic.to_owned(),
        })
    }
}

#[async_trait::async_trait]
impl AudioChunkConsumer for KafkaAsrProducer {
    async fn consume(&self, chunk: AudioChunk) -> Result<()> {
        let metadata = ChunkMetadata::from(&chunk);
        let metadata_json = serde_json::to_string(&metadata)
            .map_err(|e| PipelineError::Consumer(format!("metadata serialization failed: {e}")))?;

        let headers = OwnedHeaders::new()
            .insert(Header {
                key: "chunk_metadata",
                value: Some(metadata_json.as_bytes()),
            })
            .insert(Header {
                key: "chunk_id",
                value: Some(chunk.chunk_id.as_bytes()),
            })
            .insert(Header {
                key: "session_id",
                value: Some(chunk.session_id.as_bytes()),
            })
            .insert(Header {
                key: "source_uri",
                value: Some(chunk.source_uri.as_bytes()),
            })
            .insert(Header {
                key: "sample_rate",
                value: Some(chunk.sample_rate.to_string().as_bytes()),
            })
            .insert(Header {
                key: "channels",
                value: Some(chunk.channels.to_string().as_bytes()),
            })
            .insert(Header {
                key: "sample_format",
                value: Some(chunk.sample_format.as_bytes()),
            })
            .insert(Header {
                key: "start_time_ms",
                value: Some(chunk.start_time_ms.to_string().as_bytes()),
            })
            .insert(Header {
                key: "end_time_ms",
                value: Some(chunk.end_time_ms.to_string().as_bytes()),
            })
            .insert(Header {
                key: "duration_ms",
                value: Some(metadata.duration_ms.to_string().as_bytes()),
            })
            .insert(Header {
                key: "sequence_no",
                value: Some(chunk.sequence_no.to_string().as_bytes()),
            })
            .insert(Header {
                key: "payload_bytes",
                value: Some(chunk.samples.len().to_string().as_bytes()),
            });

        let record = FutureRecord::to(&self.topic)
            .key(&chunk.session_id)
            .payload(chunk.samples.as_ref())
            .headers(headers);

        self.producer
            .send(record, Duration::from_secs(5))
            .await
            .map_err(|(err, _)| {
                PipelineError::Consumer(format!("kafka send failed: {err}"))
            })?;

        tracing::debug!(
            chunk_id = %chunk.chunk_id,
            session_id = %chunk.session_id,
            seq = chunk.sequence_no,
            topic = %self.topic,
            "audio chunk published to kafka"
        );

        Ok(())
    }
}

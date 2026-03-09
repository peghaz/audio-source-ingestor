//! Quick smoke test: sends 5 sample audio chunks to Kafka.
//!
//! Usage:
//!   cargo run --example kafka_test
//!
//! Requires a running Kafka broker at localhost:9092 (see docker-compose.yaml).

use bytes::Bytes;
use domain::AudioChunk;
use pipeline::{AudioChunkConsumer, KafkaAsrProducer};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let brokers = std::env::var("KAFKA_BROKERS").unwrap_or_else(|_| "localhost:9092".into());
    let topic = std::env::var("KAFKA_ASR_TOPIC").unwrap_or_else(|_| "asr-audio-chunks".into());

    println!("Connecting to Kafka at {brokers}, topic: {topic}");

    let producer = KafkaAsrProducer::new(&brokers, &topic)
        .expect("failed to create Kafka producer");

    // Generate 5 dummy chunks (silence — all zeros, 16kHz mono s16le, 1 second each)
    let one_second_bytes = 16_000 * 2; // 16kHz * 2 bytes per sample (s16le)
    for seq in 0..5 {
        let chunk = AudioChunk {
            chunk_id: format!("chunk-{seq}"),
            session_id: "test-session-1".into(),
            source_uri: "https://stream.live.vc.bbcmedia.co.uk/bbc_world_service".into(),
            samples: Bytes::from(vec![0u8; one_second_bytes]),
            sample_rate: 16_000,
            channels: 1,
            sample_format: "s16le".into(),
            start_time_ms: seq * 1000,
            end_time_ms: (seq + 1) * 1000,
            sequence_no: seq,
        };

        producer.consume(chunk).await?;
        println!("Sent chunk-{seq} ({one_second_bytes} bytes)");
    }

    println!("Done! Check Kafka UI at http://localhost:8881 → topic '{topic}'");
    Ok(())
}

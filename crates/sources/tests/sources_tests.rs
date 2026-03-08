use std::time::Duration;

use async_trait::async_trait;
use domain::{
    AudioSource, DomainError, PCMFrameBatch, SourceCapabilities, SourceMetadata, SourceSpec,
};
use media_core::MediaBackend;
use sources::{AudioSourceFactory, BackendAudioSource, HealthStatus, Reconnector, SourceRuntimeState};

// === AudioSourceFactory tests ===

#[test]
fn file_capabilities() {
    let spec = SourceSpec::File {
        source_id: "f1".into(),
        path: "/audio.wav".into(),
    };
    let caps = AudioSourceFactory::capabilities_for(&spec);
    assert!(!caps.live);
    assert!(caps.finite);
    assert!(caps.seekable);
    assert!(!caps.reconnectable);
}

#[test]
fn http_capabilities() {
    let spec = SourceSpec::HttpUrl {
        source_id: "h1".into(),
        url: "https://example.com/audio.mp3".into(),
    };
    let caps = AudioSourceFactory::capabilities_for(&spec);
    assert!(!caps.live);
    assert!(caps.finite);
    assert!(!caps.seekable);
    assert!(caps.reconnectable);
}

#[test]
fn rtsp_capabilities() {
    let spec = SourceSpec::Rtsp {
        source_id: "r1".into(),
        url: "rtsp://camera.local/live".into(),
    };
    let caps = AudioSourceFactory::capabilities_for(&spec);
    assert!(caps.live);
    assert!(!caps.finite);
    assert!(!caps.seekable);
    assert!(caps.reconnectable);
}

#[test]
fn hls_capabilities() {
    let spec = SourceSpec::Hls {
        source_id: "hls1".into(),
        manifest_url: "https://cdn.example.com/live.m3u8".into(),
    };
    let caps = AudioSourceFactory::capabilities_for(&spec);
    assert!(!caps.live);
    assert!(caps.finite);
    assert!(!caps.seekable);
    assert!(caps.reconnectable);
}

#[test]
fn device_capabilities() {
    let spec = SourceSpec::Device {
        source_id: "d1".into(),
        device_id: "hw:0,0".into(),
    };
    let caps = AudioSourceFactory::capabilities_for(&spec);
    assert!(caps.live);
    assert!(!caps.finite);
    assert!(!caps.seekable);
    assert!(!caps.reconnectable);
}

// === BackendAudioSource tests ===

struct MockBackend;

#[async_trait]
impl MediaBackend for MockBackend {
    async fn open(&mut self, _spec: &SourceSpec) -> media_core::Result<()> {
        Ok(())
    }
    async fn read_frames(&mut self) -> media_core::Result<Option<PCMFrameBatch>> {
        Ok(None)
    }
    async fn probe(&self) -> media_core::Result<SourceMetadata> {
        Ok(SourceMetadata {
            source_id: "mock".into(),
            container_format: None,
            codec: None,
            sample_rate: None,
            channels: None,
            duration_ms: None,
        })
    }
    async fn close(&mut self) -> media_core::Result<()> {
        Ok(())
    }
}

fn make_source() -> BackendAudioSource {
    BackendAudioSource::new(
        Box::new(MockBackend),
        SourceMetadata {
            source_id: "test-src".into(),
            container_format: Some("wav".into()),
            codec: Some("pcm_s16le".into()),
            sample_rate: Some(16_000),
            channels: Some(1),
            duration_ms: Some(10_000),
        },
        SourceCapabilities {
            live: false,
            finite: true,
            seekable: true,
            reconnectable: false,
        },
    )
}

#[test]
fn initial_state_is_idle() {
    let src = make_source();
    assert_eq!(src.state(), SourceRuntimeState::Idle);
}

#[tokio::test]
async fn open_transitions_to_open() {
    let mut src = make_source();
    src.open().await.unwrap();
    assert_eq!(src.state(), SourceRuntimeState::Open);
}

#[tokio::test]
async fn read_packet_after_open_returns_none() {
    let mut src = make_source();
    src.open().await.unwrap();
    let pkt = src.read_packet().await.unwrap();
    assert!(pkt.is_none());
    assert_eq!(src.state(), SourceRuntimeState::Reading);
}

#[tokio::test]
async fn read_packet_before_open_returns_error() {
    let mut src = make_source();
    let result = src.read_packet().await;
    assert!(result.is_err());
    match result.unwrap_err() {
        DomainError::SourceNotOpen => {}
        other => panic!("expected SourceNotOpen, got: {other}"),
    }
}

#[tokio::test]
async fn close_transitions_to_closed() {
    let mut src = make_source();
    src.open().await.unwrap();
    src.close().await.unwrap();
    assert_eq!(src.state(), SourceRuntimeState::Closed);
}

#[test]
fn metadata_returns_correct_data() {
    let src = make_source();
    assert_eq!(src.metadata().source_id, "test-src");
    assert_eq!(src.metadata().sample_rate, Some(16_000));
}

#[test]
fn capabilities_returns_correct_data() {
    let src = make_source();
    assert!(!src.capabilities().live);
    assert!(src.capabilities().finite);
    assert!(src.capabilities().seekable);
}

// === Reconnector tests ===

#[test]
fn reconnector_default_values() {
    let r = Reconnector::default();
    assert!(r.should_retry());
    assert_eq!(r.next_delay(), Duration::from_secs(1));
}

#[test]
fn reconnector_should_retry_within_limit() {
    let r = Reconnector::new(3, Duration::from_millis(100), Duration::from_secs(5));
    assert!(r.should_retry());
}

#[test]
fn reconnector_should_retry_false_after_max() {
    let mut r = Reconnector::new(2, Duration::from_millis(100), Duration::from_secs(5));
    r.on_failure();
    r.on_failure();
    assert!(!r.should_retry());
}

#[test]
fn reconnector_exponential_backoff() {
    let mut r = Reconnector::new(10, Duration::from_millis(100), Duration::from_secs(60));
    // attempt 0: 100 * 2^0 = 100ms
    assert_eq!(r.next_delay(), Duration::from_millis(100));
    r.on_failure();
    // attempt 1: 100 * 2^1 = 200ms
    assert_eq!(r.next_delay(), Duration::from_millis(200));
    r.on_failure();
    // attempt 2: 100 * 2^2 = 400ms
    assert_eq!(r.next_delay(), Duration::from_millis(400));
    r.on_failure();
    // attempt 3: 100 * 2^3 = 800ms
    assert_eq!(r.next_delay(), Duration::from_millis(800));
}

#[test]
fn reconnector_delay_capped_at_max() {
    let mut r = Reconnector::new(20, Duration::from_secs(1), Duration::from_secs(10));
    for _ in 0..15 {
        r.on_failure();
    }
    assert_eq!(r.next_delay(), Duration::from_secs(10));
}

#[test]
fn reconnector_reset_clears_attempt_counter() {
    let mut r = Reconnector::new(3, Duration::from_millis(100), Duration::from_secs(5));
    r.on_failure();
    r.on_failure();
    r.on_failure();
    assert!(!r.should_retry());
    r.reset();
    assert!(r.should_retry());
    assert_eq!(r.next_delay(), Duration::from_millis(100));
}

#[test]
fn reconnector_single_retry_limit() {
    let mut r = Reconnector::new(1, Duration::from_millis(50), Duration::from_secs(1));
    assert!(r.should_retry());
    r.on_failure();
    assert!(!r.should_retry());
}

#[test]
fn reconnector_zero_retries_never_should_retry() {
    let r = Reconnector::new(0, Duration::from_millis(50), Duration::from_secs(1));
    assert!(!r.should_retry());
}

// === HealthStatus tests ===

#[test]
fn health_status_serde_roundtrip() {
    for status in [
        HealthStatus::Healthy,
        HealthStatus::Degraded,
        HealthStatus::Unhealthy,
    ] {
        let json = serde_json::to_string(&status).unwrap();
        let back: HealthStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(status, back);
    }
}

#[test]
fn health_status_serde_screaming_snake_case() {
    assert_eq!(
        serde_json::to_string(&HealthStatus::Healthy).unwrap(),
        "\"HEALTHY\""
    );
    assert_eq!(
        serde_json::to_string(&HealthStatus::Unhealthy).unwrap(),
        "\"UNHEALTHY\""
    );
}

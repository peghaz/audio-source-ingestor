use std::collections::HashSet;

use bytes::Bytes;
use domain::{
    AudioChunk, DomainError, EncodedPacket, PCMFrameBatch, SessionId, SessionState, SessionStatus,
    SourceCapabilities, SourceMetadata, SourceSpec, SourceType,
};

// === SessionId tests ===

#[test]
fn session_id_new_creates_session_id() {
    let id = SessionId::new("abc-123");
    assert_eq!(id.as_str(), "abc-123");
}

#[test]
fn session_id_new_accepts_string() {
    let id = SessionId::new(String::from("owned"));
    assert_eq!(id.as_str(), "owned");
}

#[test]
fn session_id_display_formats_inner_value() {
    let id = SessionId::new("sess-42");
    assert_eq!(format!("{id}"), "sess-42");
}

#[test]
fn session_id_equality() {
    let a = SessionId::new("x");
    let b = SessionId::new("x");
    let c = SessionId::new("y");
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn session_id_hash_usable_in_set() {
    let mut set = HashSet::new();
    set.insert(SessionId::new("a"));
    set.insert(SessionId::new("a"));
    set.insert(SessionId::new("b"));
    assert_eq!(set.len(), 2);
}

#[test]
fn session_id_clone_produces_equal_value() {
    let id = SessionId::new("clone-me");
    let cloned = id.clone();
    assert_eq!(id, cloned);
}

#[test]
fn session_id_serde_roundtrip() {
    let id = SessionId::new("sess-1");
    let json = serde_json::to_string(&id).unwrap();
    let back: SessionId = serde_json::from_str(&json).unwrap();
    assert_eq!(id, back);
}

// === SourceSpec tests ===

fn file_spec() -> SourceSpec {
    SourceSpec::File {
        source_id: "f1".into(),
        path: "/tmp/audio.wav".into(),
    }
}

fn http_spec() -> SourceSpec {
    SourceSpec::HttpUrl {
        source_id: "h1".into(),
        url: "https://example.com/stream.mp3".into(),
    }
}

fn rtsp_spec() -> SourceSpec {
    SourceSpec::Rtsp {
        source_id: "r1".into(),
        url: "rtsp://cam.local/live".into(),
    }
}

fn hls_spec() -> SourceSpec {
    SourceSpec::Hls {
        source_id: "hls1".into(),
        manifest_url: "https://cdn.example.com/live.m3u8".into(),
    }
}

fn device_spec() -> SourceSpec {
    SourceSpec::Device {
        source_id: "d1".into(),
        device_id: "hw:0,0".into(),
    }
}

#[test]
fn source_id_for_each_variant() {
    assert_eq!(file_spec().source_id(), "f1");
    assert_eq!(http_spec().source_id(), "h1");
    assert_eq!(rtsp_spec().source_id(), "r1");
    assert_eq!(hls_spec().source_id(), "hls1");
    assert_eq!(device_spec().source_id(), "d1");
}

#[test]
fn source_type_for_each_variant() {
    assert_eq!(file_spec().source_type(), SourceType::File);
    assert_eq!(http_spec().source_type(), SourceType::HttpUrl);
    assert_eq!(rtsp_spec().source_type(), SourceType::Rtsp);
    assert_eq!(hls_spec().source_type(), SourceType::Hls);
    assert_eq!(device_spec().source_type(), SourceType::Device);
}

#[test]
fn source_spec_serde_roundtrip_file() {
    let spec = file_spec();
    let json = serde_json::to_string(&spec).unwrap();
    let back: SourceSpec = serde_json::from_str(&json).unwrap();
    assert_eq!(back.source_id(), "f1");
    assert_eq!(back.source_type(), SourceType::File);
}

#[test]
fn source_spec_serde_roundtrip_rtsp() {
    let spec = rtsp_spec();
    let json = serde_json::to_string(&spec).unwrap();
    let back: SourceSpec = serde_json::from_str(&json).unwrap();
    assert_eq!(back.source_id(), "r1");
    assert_eq!(back.source_type(), SourceType::Rtsp);
}

#[test]
fn source_spec_serde_tagged_enum_uses_type_field() {
    let spec = file_spec();
    let json = serde_json::to_string(&spec).unwrap();
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["type"], "file");
}

#[test]
fn source_type_serde_screaming_snake_case() {
    let json = serde_json::to_string(&SourceType::HttpUrl).unwrap();
    assert_eq!(json, "\"HTTP_URL\"");
}

// === SessionState / SessionStatus tests ===

#[test]
fn session_state_serde_roundtrip() {
    for state in [
        SessionState::Created,
        SessionState::Starting,
        SessionState::Running,
        SessionState::Stopping,
        SessionState::Stopped,
        SessionState::Failed,
    ] {
        let json = serde_json::to_string(&state).unwrap();
        let back: SessionState = serde_json::from_str(&json).unwrap();
        assert_eq!(state, back);
    }
}

#[test]
fn session_state_screaming_snake_case() {
    let json = serde_json::to_string(&SessionState::Running).unwrap();
    assert_eq!(json, "\"RUNNING\"");
}

#[test]
fn session_status_serde_roundtrip() {
    let status = SessionStatus {
        session_id: SessionId::new("s-1"),
        state: SessionState::Running,
        source_summary: "File".into(),
        error_message: None,
    };
    let json = serde_json::to_string(&status).unwrap();
    let back: SessionStatus = serde_json::from_str(&json).unwrap();
    assert_eq!(back.session_id, SessionId::new("s-1"));
    assert_eq!(back.state, SessionState::Running);
    assert!(back.error_message.is_none());
}

#[test]
fn session_status_with_error() {
    let status = SessionStatus {
        session_id: SessionId::new("s-2"),
        state: SessionState::Failed,
        source_summary: "Rtsp".into(),
        error_message: Some("connection refused".into()),
    };
    let json = serde_json::to_string(&status).unwrap();
    let back: SessionStatus = serde_json::from_str(&json).unwrap();
    assert_eq!(back.error_message.as_deref(), Some("connection refused"));
}

// === DomainError tests ===

#[test]
fn display_unsupported_source_type() {
    let e = DomainError::UnsupportedSourceType("foobar".into());
    assert_eq!(e.to_string(), "unsupported source type: foobar");
}

#[test]
fn display_source_not_open() {
    let e = DomainError::SourceNotOpen;
    assert_eq!(e.to_string(), "source is not open");
}

#[test]
fn display_end_of_stream() {
    let e = DomainError::EndOfStream;
    assert_eq!(e.to_string(), "end of stream");
}

#[test]
fn display_internal() {
    let e = DomainError::Internal("disk full".into());
    assert_eq!(e.to_string(), "internal error: disk full");
}

#[test]
fn result_type_alias_works() {
    let ok: domain::Result<u32> = Ok(42);
    assert!(ok.is_ok());

    let err: domain::Result<u32> = Err(DomainError::EndOfStream);
    assert!(err.is_err());
}

// === AudioChunk / EncodedPacket / PCMFrameBatch tests ===

#[test]
fn encoded_packet_construction() {
    let pkt = EncodedPacket {
        payload: Bytes::from_static(b"aac-data"),
        pts_ms: Some(1000),
        end_of_stream: false,
    };
    assert_eq!(pkt.payload.len(), 8);
    assert_eq!(pkt.pts_ms, Some(1000));
    assert!(!pkt.end_of_stream);
}

#[test]
fn encoded_packet_end_of_stream() {
    let pkt = EncodedPacket {
        payload: Bytes::new(),
        pts_ms: None,
        end_of_stream: true,
    };
    assert!(pkt.end_of_stream);
    assert!(pkt.payload.is_empty());
}

#[test]
fn pcm_frame_batch_construction() {
    let samples = Bytes::from(vec![0u8; 3200]);
    let batch = PCMFrameBatch {
        samples: samples.clone(),
        sample_rate: 16_000,
        channels: 1,
        sample_format: "s16le".into(),
        frame_count: 1600,
        start_time_ms: 0,
        end_time_ms: 100,
    };
    assert_eq!(batch.samples.len(), 3200);
    assert_eq!(batch.sample_rate, 16_000);
    assert_eq!(batch.channels, 1);
    assert_eq!(batch.frame_count, 1600);
}

#[test]
fn audio_chunk_construction() {
    let chunk = AudioChunk {
        chunk_id: "chunk-0".into(),
        session_id: "session-1".into(),
        source_uri: "/data/audio.wav".into(),
        samples: Bytes::from(vec![0u8; 160_000]),
        sample_rate: 16_000,
        channels: 1,
        sample_format: "s16le".into(),
        start_time_ms: 0,
        end_time_ms: 5000,
        sequence_no: 0,
    };
    assert_eq!(chunk.chunk_id, "chunk-0");
    assert_eq!(chunk.session_id, "session-1");
    assert_eq!(chunk.source_uri, "/data/audio.wav");
    assert_eq!(chunk.samples.len(), 160_000);
    assert_eq!(chunk.sequence_no, 0);
    assert_eq!(chunk.end_time_ms - chunk.start_time_ms, 5000);
}

#[test]
fn audio_chunk_clone_preserves_data() {
    let chunk = AudioChunk {
        chunk_id: "chunk-1".into(),
        session_id: "session-2".into(),
        source_uri: "http://example.com/audio.mp3".into(),
        samples: Bytes::from_static(b"pcm"),
        sample_rate: 44_100,
        channels: 2,
        sample_format: "f32le".into(),
        start_time_ms: 100,
        end_time_ms: 200,
        sequence_no: 1,
    };
    let cloned = chunk.clone();
    assert_eq!(cloned.chunk_id, "chunk-1");
    assert_eq!(cloned.session_id, "session-2");
    assert_eq!(cloned.source_uri, "http://example.com/audio.mp3");
    assert_eq!(cloned.samples, chunk.samples);
    assert_eq!(cloned.sequence_no, 1);
}

// === SourceMetadata tests ===

#[test]
fn source_metadata_serde_roundtrip_full() {
    let meta = SourceMetadata {
        source_id: "s1".into(),
        container_format: Some("wav".into()),
        codec: Some("pcm_s16le".into()),
        sample_rate: Some(16_000),
        channels: Some(1),
        duration_ms: Some(30_000),
    };
    let json = serde_json::to_string(&meta).unwrap();
    let back: SourceMetadata = serde_json::from_str(&json).unwrap();
    assert_eq!(back.source_id, "s1");
    assert_eq!(back.codec.as_deref(), Some("pcm_s16le"));
    assert_eq!(back.sample_rate, Some(16_000));
    assert_eq!(back.duration_ms, Some(30_000));
}

#[test]
fn source_metadata_serde_roundtrip_partial() {
    let meta = SourceMetadata {
        source_id: "live-1".into(),
        container_format: None,
        codec: None,
        sample_rate: None,
        channels: None,
        duration_ms: None,
    };
    let json = serde_json::to_string(&meta).unwrap();
    let back: SourceMetadata = serde_json::from_str(&json).unwrap();
    assert_eq!(back.source_id, "live-1");
    assert!(back.duration_ms.is_none());
}

// === SourceCapabilities tests ===

#[test]
fn source_capabilities_serde_roundtrip() {
    let caps = SourceCapabilities {
        live: true,
        finite: false,
        seekable: false,
        reconnectable: true,
    };
    let json = serde_json::to_string(&caps).unwrap();
    let back: SourceCapabilities = serde_json::from_str(&json).unwrap();
    assert!(back.live);
    assert!(!back.finite);
    assert!(!back.seekable);
    assert!(back.reconnectable);
}

#[test]
fn source_capabilities_file_like() {
    let caps = SourceCapabilities {
        live: false,
        finite: true,
        seekable: true,
        reconnectable: false,
    };
    assert!(!caps.live);
    assert!(caps.finite);
    assert!(caps.seekable);
}

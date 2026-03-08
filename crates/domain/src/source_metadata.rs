use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceMetadata {
    pub source_id: String,
    pub container_format: Option<String>,
    pub codec: Option<String>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u16>,
    pub duration_ms: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde_roundtrip_full() {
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
    fn serde_roundtrip_partial() {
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
}

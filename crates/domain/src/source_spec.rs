use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SourceSpec {
    File {
        source_id: String,
        path: String,
    },
    HttpUrl {
        source_id: String,
        url: String,
    },
    Rtsp {
        source_id: String,
        url: String,
    },
    Hls {
        source_id: String,
        manifest_url: String,
    },
    Device {
        source_id: String,
        device_id: String,
    },
}

impl SourceSpec {
    pub fn source_id(&self) -> &str {
        match self {
            Self::File { source_id, .. }
            | Self::HttpUrl { source_id, .. }
            | Self::Rtsp { source_id, .. }
            | Self::Hls { source_id, .. }
            | Self::Device { source_id, .. } => source_id,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SourceType {
    File,
    HttpUrl,
    Rtsp,
    Hls,
    Device,
}

impl SourceSpec {
    pub fn source_type(&self) -> SourceType {
        match self {
            Self::File { .. } => SourceType::File,
            Self::HttpUrl { .. } => SourceType::HttpUrl,
            Self::Rtsp { .. } => SourceType::Rtsp,
            Self::Hls { .. } => SourceType::Hls,
            Self::Device { .. } => SourceType::Device,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn serde_roundtrip_file() {
        let spec = file_spec();
        let json = serde_json::to_string(&spec).unwrap();
        let back: SourceSpec = serde_json::from_str(&json).unwrap();
        assert_eq!(back.source_id(), "f1");
        assert_eq!(back.source_type(), SourceType::File);
    }

    #[test]
    fn serde_roundtrip_rtsp() {
        let spec = rtsp_spec();
        let json = serde_json::to_string(&spec).unwrap();
        let back: SourceSpec = serde_json::from_str(&json).unwrap();
        assert_eq!(back.source_id(), "r1");
        assert_eq!(back.source_type(), SourceType::Rtsp);
    }

    #[test]
    fn serde_tagged_enum_uses_type_field() {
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
}

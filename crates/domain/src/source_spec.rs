use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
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


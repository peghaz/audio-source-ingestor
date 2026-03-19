//! Audio source specifications.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Specification describing where to ingest audio from.
///
/// The request body for `POST /sources` is this enum directly.
/// The `"type"` field selects the variant:
///
/// | `type` | Required fields | Description |
/// |---|---|---|
/// | `"file"` | `source_id`, `path` | Local audio file |
/// | `"http_url"` | `source_id`, `url` | Audio resource over HTTP(S) |
/// | `"rtsp"` | `source_id`, `url` | Live RTSP stream |
/// | `"hls"` | `source_id`, `manifest_url` | HLS manifest (`.m3u8`) |
/// | `"device"` | `source_id`, `device_id` | Local capture device |
///
/// Example (`file`):
///
/// ```json
/// { "type": "file", "source_id": "rec-01", "path": "/data/audio.wav" }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SourceSpec {
    /// Local file on disk.
    File {
        /// Unique source identifier.
        source_id: String,
        /// Filesystem path to the audio file.
        path: String,
    },
    /// Audio served over HTTP(S).
    HttpUrl {
        /// Unique source identifier.
        source_id: String,
        /// Full URL of the audio resource.
        url: String,
    },
    /// Live RTSP stream.
    Rtsp {
        /// Unique source identifier.
        source_id: String,
        /// RTSP endpoint URL.
        url: String,
    },
    /// HTTP Live Streaming (HLS) manifest.
    Hls {
        /// Unique source identifier.
        source_id: String,
        /// URL of the HLS manifest (`.m3u8`).
        manifest_url: String,
    },
    /// Local audio capture device.
    Device {
        /// Unique source identifier.
        source_id: String,
        /// Platform-specific device identifier.
        device_id: String,
    },
}

impl SourceSpec {
    /// Return the `source_id` common to all variants.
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

/// Discriminant for [`SourceSpec`] variants.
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
    /// Return the URI or path that identifies this source.
    pub fn source_uri(&self) -> &str {
        match self {
            Self::File { path, .. } => path,
            Self::HttpUrl { url, .. } => url,
            Self::Rtsp { url, .. } => url,
            Self::Hls { manifest_url, .. } => manifest_url,
            Self::Device { device_id, .. } => device_id,
        }
    }

    /// Derive the [`SourceType`] discriminant from this spec.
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


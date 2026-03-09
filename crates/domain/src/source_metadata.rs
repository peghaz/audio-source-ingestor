//! Metadata extracted from media probes.

use serde::{Deserialize, Serialize};

/// Technical metadata about a media source, typically populated by a probe.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceMetadata {
    /// Identifier of the source this metadata describes.
    pub source_id: String,
    /// Container format (e.g. `"mp4"`, `"ogg"`).
    pub container_format: Option<String>,
    /// Audio codec (e.g. `"aac"`, `"opus"`).
    pub codec: Option<String>,
    /// Sample rate in Hz.
    pub sample_rate: Option<u32>,
    /// Number of audio channels.
    pub channels: Option<u16>,
    /// Total duration in milliseconds, if known.
    pub duration_ms: Option<u64>,
}


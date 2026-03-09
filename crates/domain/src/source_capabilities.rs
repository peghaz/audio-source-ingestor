//! Capability descriptors for audio sources.

use serde::{Deserialize, Serialize};

/// Describes the runtime capabilities of an audio source.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceCapabilities {
    /// `true` for real-time streams (RTSP, devices).
    pub live: bool,
    /// `true` when the stream has a known end (files, HTTP downloads).
    pub finite: bool,
    /// `true` if the source supports seeking.
    pub seekable: bool,
    /// `true` if the source can be transparently reconnected on failure.
    pub reconnectable: bool,
}


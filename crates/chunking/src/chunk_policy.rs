//! Chunk assembly configuration.

use serde::{Deserialize, Serialize};

/// Configuration policy for chunk assembly.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkPolicy {
    /// Target duration per audio chunk in milliseconds.
    pub target_duration_ms: u64,
    /// Maximum allowed latency before a partial flush.
    pub max_latency_ms: u64,
    /// Whether to emit a partial chunk when the session stops.
    pub emit_partial_on_stop: bool,
}

impl Default for ChunkPolicy {
    fn default() -> Self {
        Self {
            target_duration_ms: 5_000,
            max_latency_ms: 10_000,
            emit_partial_on_stop: true,
        }
    }
}


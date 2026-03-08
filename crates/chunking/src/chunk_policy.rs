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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_values() {
        let policy = ChunkPolicy::default();
        assert_eq!(policy.target_duration_ms, 5_000);
        assert_eq!(policy.max_latency_ms, 10_000);
        assert!(policy.emit_partial_on_stop);
    }

    #[test]
    fn serde_roundtrip() {
        let policy = ChunkPolicy {
            target_duration_ms: 3_000,
            max_latency_ms: 8_000,
            emit_partial_on_stop: false,
        };
        let json = serde_json::to_string(&policy).unwrap();
        let back: ChunkPolicy = serde_json::from_str(&json).unwrap();
        assert_eq!(back.target_duration_ms, 3_000);
        assert_eq!(back.max_latency_ms, 8_000);
        assert!(!back.emit_partial_on_stop);
    }
}

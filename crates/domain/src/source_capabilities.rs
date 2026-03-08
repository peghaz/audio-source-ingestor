use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceCapabilities {
    pub live: bool,
    pub finite: bool,
    pub seekable: bool,
    pub reconnectable: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde_roundtrip() {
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
    fn file_like_capabilities() {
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
}

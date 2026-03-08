use domain::{SourceCapabilities, SourceSpec};

pub type AudioSourceBox = Box<dyn domain::AudioSource>;

/// Factory for creating audio sources from a specification.
pub struct AudioSourceFactory;

impl AudioSourceFactory {
    /// Determine the capabilities for a given source spec.
    pub fn capabilities_for(spec: &SourceSpec) -> SourceCapabilities {
        match spec {
            SourceSpec::File { .. } => SourceCapabilities {
                live: false,
                finite: true,
                seekable: true,
                reconnectable: false,
            },
            SourceSpec::HttpUrl { .. } | SourceSpec::Hls { .. } => SourceCapabilities {
                live: false,
                finite: true,
                seekable: false,
                reconnectable: true,
            },
            SourceSpec::Rtsp { .. } => SourceCapabilities {
                live: true,
                finite: false,
                seekable: false,
                reconnectable: true,
            },
            SourceSpec::Device { .. } => SourceCapabilities {
                live: true,
                finite: false,
                seekable: false,
                reconnectable: false,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_capabilities() {
        let spec = SourceSpec::File {
            source_id: "f1".into(),
            path: "/audio.wav".into(),
        };
        let caps = AudioSourceFactory::capabilities_for(&spec);
        assert!(!caps.live);
        assert!(caps.finite);
        assert!(caps.seekable);
        assert!(!caps.reconnectable);
    }

    #[test]
    fn http_capabilities() {
        let spec = SourceSpec::HttpUrl {
            source_id: "h1".into(),
            url: "https://example.com/audio.mp3".into(),
        };
        let caps = AudioSourceFactory::capabilities_for(&spec);
        assert!(!caps.live);
        assert!(caps.finite);
        assert!(!caps.seekable);
        assert!(caps.reconnectable);
    }

    #[test]
    fn rtsp_capabilities() {
        let spec = SourceSpec::Rtsp {
            source_id: "r1".into(),
            url: "rtsp://camera.local/live".into(),
        };
        let caps = AudioSourceFactory::capabilities_for(&spec);
        assert!(caps.live);
        assert!(!caps.finite);
        assert!(!caps.seekable);
        assert!(caps.reconnectable);
    }

    #[test]
    fn hls_capabilities() {
        let spec = SourceSpec::Hls {
            source_id: "hls1".into(),
            manifest_url: "https://cdn.example.com/live.m3u8".into(),
        };
        let caps = AudioSourceFactory::capabilities_for(&spec);
        assert!(!caps.live);
        assert!(caps.finite);
        assert!(!caps.seekable);
        assert!(caps.reconnectable);
    }

    #[test]
    fn device_capabilities() {
        let spec = SourceSpec::Device {
            source_id: "d1".into(),
            device_id: "hw:0,0".into(),
        };
        let caps = AudioSourceFactory::capabilities_for(&spec);
        assert!(caps.live);
        assert!(!caps.finite);
        assert!(!caps.seekable);
        assert!(!caps.reconnectable);
    }
}

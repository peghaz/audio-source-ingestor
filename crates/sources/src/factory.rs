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


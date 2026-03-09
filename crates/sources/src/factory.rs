//! Factory for constructing audio sources from specifications.

use domain::{SourceCapabilities, SourceSpec};

/// Type alias for a boxed [`domain::AudioSource`].
pub type AudioSourceBox = Box<dyn domain::AudioSource>;

/// Factory for creating audio sources from a [`SourceSpec`].
pub struct AudioSourceFactory;

impl AudioSourceFactory {
    /// Determine the runtime capabilities for a given source spec.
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


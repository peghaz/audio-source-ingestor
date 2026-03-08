use domain::SourceSpec;

/// Builds a GStreamer pipeline string for a given source specification.
pub struct PipelineBuilder;

impl PipelineBuilder {
    /// Construct the pipeline description for decoding audio from the given spec.
    ///
    /// The resulting pipeline ends with an appsink element that outputs
    /// normalized PCM audio (S16LE, mono, 16 kHz by default).
    pub fn build_description(spec: &SourceSpec) -> String {
        match spec {
            SourceSpec::File { path, .. } => {
                format!(
                    "filesrc location={path} ! decodebin ! audioconvert ! audioresample \
                     ! audio/x-raw,format=S16LE,rate=16000,channels=1 ! appsink name=sink"
                )
            }
            SourceSpec::HttpUrl { url, .. } => {
                format!(
                    "souphttpsrc location={url} ! decodebin ! audioconvert ! audioresample \
                     ! audio/x-raw,format=S16LE,rate=16000,channels=1 ! appsink name=sink"
                )
            }
            SourceSpec::Rtsp { url, .. } => {
                format!(
                    "rtspsrc location={url} ! decodebin ! audioconvert ! audioresample \
                     ! audio/x-raw,format=S16LE,rate=16000,channels=1 ! appsink name=sink"
                )
            }
            SourceSpec::Hls { manifest_url, .. } => {
                format!(
                    "souphttpsrc location={manifest_url} ! hlsdemux ! decodebin \
                     ! audioconvert ! audioresample \
                     ! audio/x-raw,format=S16LE,rate=16000,channels=1 ! appsink name=sink"
                )
            }
            SourceSpec::Device { device_id, .. } => {
                format!(
                    "pulsesrc device={device_id} ! audioconvert ! audioresample \
                     ! audio/x-raw,format=S16LE,rate=16000,channels=1 ! appsink name=sink"
                )
            }
        }
    }
}

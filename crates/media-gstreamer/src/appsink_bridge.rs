/// Bridge between a GStreamer `appsink` element and application-level frame buffers.
///
/// In the real implementation this will:
/// 1. Pull `gst::Sample` from the appsink callback or pull model
/// 2. Extract the `gst::Buffer` and map it read-only
/// 3. Copy the raw bytes into a `PCMFrameBatch`
///
/// This is a stub awaiting the real GStreamer integration.
pub struct AppSinkBridge;

impl AppSinkBridge {
    pub fn new() -> Self {
        Self
    }
}

impl Default for AppSinkBridge {
    fn default() -> Self {
        Self::new()
    }
}

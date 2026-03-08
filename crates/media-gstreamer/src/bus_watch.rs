/// Watches the GStreamer bus for messages (EOS, errors, state changes, etc.)
/// and converts them into application-level events.
///
/// Stub awaiting real GStreamer integration.
pub struct BusWatch;

impl BusWatch {
    pub fn new() -> Self {
        Self
    }
}

impl Default for BusWatch {
    fn default() -> Self {
        Self::new()
    }
}

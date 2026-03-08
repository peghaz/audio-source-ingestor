//! Caps negotiation utilities.
//!
//! Converts between GStreamer `gst::Caps` and the internal normalized
//! audio representation (sample rate, channels, format).
//!
//! Stub awaiting real GStreamer integration.

/// Target audio caps for normalized output.
pub struct TargetCaps {
    pub sample_rate: u32,
    pub channels: u16,
    pub format: String,
}

impl Default for TargetCaps {
    fn default() -> Self {
        Self {
            sample_rate: 16_000,
            channels: 1,
            format: "S16LE".to_string(),
        }
    }
}

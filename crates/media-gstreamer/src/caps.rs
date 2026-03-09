//! Caps negotiation utilities.
//!
//! Converts between GStreamer `gst::Caps` and the internal normalized
//! audio representation (sample rate, channels, format).

/// Target audio caps for normalized output.
pub struct TargetCaps {
    /// Target sample rate in Hz.
    pub sample_rate: u32,
    /// Target number of channels.
    pub channels: u16,
    /// Target sample format (e.g. `"S16LE"`).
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

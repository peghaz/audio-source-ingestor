/// FFmpeg-based resampler (stub).
///
/// Wraps `ffmpeg_next::software::resampling` to convert audio between
/// sample rates, channel layouts, and sample formats.
pub struct Resampler {
    pub target_sample_rate: u32,
    pub target_channels: u16,
}

impl Resampler {
    pub fn new(target_sample_rate: u32, target_channels: u16) -> Self {
        Self {
            target_sample_rate,
            target_channels,
        }
    }
}

impl Default for Resampler {
    fn default() -> Self {
        Self::new(16_000, 1)
    }
}

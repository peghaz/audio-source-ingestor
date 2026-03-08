use async_trait::async_trait;

use domain::{EncodedPacket, PCMFrameBatch};
use media_core::{Decoder, MediaError, Result};

/// FFmpeg-based decoder (stub).
pub struct FfmpegDecoder;

impl FfmpegDecoder {
    pub fn new() -> Self {
        Self
    }
}

impl Default for FfmpegDecoder {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Decoder for FfmpegDecoder {
    async fn decode(&mut self, _packet: EncodedPacket) -> Result<PCMFrameBatch> {
        Err(MediaError::Decode(
            "FFmpeg decoder stub: not yet implemented".into(),
        ))
    }

    async fn flush(&mut self) -> Result<Option<PCMFrameBatch>> {
        Ok(None)
    }
}

use async_trait::async_trait;

use domain::{EncodedPacket, PCMFrameBatch};
use media_core::Decoder;

/// GStreamer-based decoder (stub).
///
/// In the real implementation, decoding happens inside the GStreamer pipeline
/// itself (via `decodebin`). This decoder would only be needed if raw encoded
/// packets are pulled from the pipeline before decoding.
pub struct GstreamerDecoder;

impl GstreamerDecoder {
    pub fn new() -> Self {
        Self
    }
}

impl Default for GstreamerDecoder {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Decoder for GstreamerDecoder {
    async fn decode(&mut self, _packet: EncodedPacket) -> media_core::Result<PCMFrameBatch> {
        Err(media_core::MediaError::Decode(
            "GStreamer decoder stub: decoding happens in-pipeline".into(),
        ))
    }

    async fn flush(&mut self) -> media_core::Result<Option<PCMFrameBatch>> {
        Ok(None)
    }
}

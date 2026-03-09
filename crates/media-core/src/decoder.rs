//! The [`Decoder`] trait for packet-level decoding.

use async_trait::async_trait;

use crate::errors::Result;
use domain::{EncodedPacket, PCMFrameBatch};

/// Decodes [`EncodedPacket`]s into [`PCMFrameBatch`]es.
#[async_trait]
pub trait Decoder: Send + Sync {
    /// Decode a single encoded packet.
    async fn decode(&mut self, packet: EncodedPacket) -> Result<PCMFrameBatch>;
    /// Flush any remaining buffered data after the stream ends.
    async fn flush(&mut self) -> Result<Option<PCMFrameBatch>>;
}

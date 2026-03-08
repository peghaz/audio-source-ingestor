use async_trait::async_trait;

use crate::errors::Result;
use domain::{EncodedPacket, PCMFrameBatch};

#[async_trait]
pub trait Decoder: Send + Sync {
    async fn decode(&mut self, packet: EncodedPacket) -> Result<PCMFrameBatch>;
    async fn flush(&mut self) -> Result<Option<PCMFrameBatch>>;
}

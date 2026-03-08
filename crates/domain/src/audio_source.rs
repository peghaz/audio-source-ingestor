use async_trait::async_trait;

use crate::audio_chunk::EncodedPacket;
use crate::errors::Result;
use crate::source_capabilities::SourceCapabilities;
use crate::source_metadata::SourceMetadata;

#[async_trait]
pub trait AudioSource: Send + Sync {
    async fn open(&mut self) -> Result<()>;
    async fn read_packet(&mut self) -> Result<Option<EncodedPacket>>;
    async fn close(&mut self) -> Result<()>;
    fn metadata(&self) -> &SourceMetadata;
    fn capabilities(&self) -> &SourceCapabilities;
}

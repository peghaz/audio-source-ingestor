//! The [`AudioSource`] trait — core abstraction for reading audio.

use async_trait::async_trait;

use crate::audio_chunk::EncodedPacket;
use crate::errors::Result;
use crate::source_capabilities::SourceCapabilities;
use crate::source_metadata::SourceMetadata;

/// A readable audio source that produces [`EncodedPacket`]s.
///
/// Implementors manage the open/read/close lifecycle and expose
/// source-level metadata and capability information.
#[async_trait]
pub trait AudioSource: Send + Sync {
    /// Open the source and prepare it for reading.
    async fn open(&mut self) -> Result<()>;
    /// Read the next encoded packet, or `None` at end-of-stream.
    async fn read_packet(&mut self) -> Result<Option<EncodedPacket>>;
    /// Close the source and release any held resources.
    async fn close(&mut self) -> Result<()>;
    /// Return metadata discovered during probe or open.
    fn metadata(&self) -> &SourceMetadata;
    /// Return the static capability descriptor for this source type.
    fn capabilities(&self) -> &SourceCapabilities;
}

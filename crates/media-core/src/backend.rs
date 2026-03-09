//! The [`MediaBackend`] trait — core media I/O contract.

use async_trait::async_trait;

use crate::errors::Result;
use domain::{PCMFrameBatch, SourceMetadata, SourceSpec};

/// The narrow media backend contract.
///
/// GStreamer and FFmpeg each implement this trait behind their own crate
/// boundary, keeping codec-level dependencies isolated.
#[async_trait]
pub trait MediaBackend: Send + Sync {
    /// Open the media source described by `spec`.
    async fn open(&mut self, spec: &SourceSpec) -> Result<()>;
    /// Read the next batch of decoded PCM frames, or `None` at end-of-stream.
    async fn read_frames(&mut self) -> Result<Option<PCMFrameBatch>>;
    /// Return metadata about the currently open source.
    async fn probe(&self) -> Result<SourceMetadata>;
    /// Close the source and release resources.
    async fn close(&mut self) -> Result<()>;
}

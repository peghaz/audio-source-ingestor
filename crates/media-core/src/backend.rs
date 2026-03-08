use async_trait::async_trait;

use crate::errors::Result;
use domain::{PCMFrameBatch, SourceMetadata, SourceSpec};

/// The narrow media backend contract.
/// GStreamer and FFmpeg implement this trait behind crate boundaries.
#[async_trait]
pub trait MediaBackend: Send + Sync {
    async fn open(&mut self, spec: &SourceSpec) -> Result<()>;
    async fn read_frames(&mut self) -> Result<Option<PCMFrameBatch>>;
    async fn probe(&self) -> Result<SourceMetadata>;
    async fn close(&mut self) -> Result<()>;
}

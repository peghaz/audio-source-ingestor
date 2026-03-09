//! The [`MediaProbe`] trait for metadata extraction.

use async_trait::async_trait;

use crate::errors::Result;
use domain::{SourceMetadata, SourceSpec};

/// Probe a media source to extract [`SourceMetadata`] without decoding.
#[async_trait]
pub trait MediaProbe: Send + Sync {
    /// Probe the given source and return its metadata.
    async fn probe(&self, spec: &SourceSpec) -> Result<SourceMetadata>;
}

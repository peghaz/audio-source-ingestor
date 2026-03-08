use async_trait::async_trait;

use crate::errors::Result;
use domain::{SourceMetadata, SourceSpec};

/// Probe a media source to extract metadata without decoding the full stream.
#[async_trait]
pub trait MediaProbe: Send + Sync {
    async fn probe(&self, spec: &SourceSpec) -> Result<SourceMetadata>;
}

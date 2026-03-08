use async_trait::async_trait;

use domain::{AudioSource, DomainError, EncodedPacket, Result, SourceCapabilities, SourceMetadata};
use media_core::MediaBackend;

/// Runtime state of a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceRuntimeState {
    Idle,
    Opening,
    Open,
    Reading,
    Reconnecting,
    Closed,
    Failed,
}

/// Generic audio source that delegates to a `MediaBackend`.
pub struct BackendAudioSource {
    #[allow(dead_code)]
    backend: Box<dyn MediaBackend>,
    metadata: SourceMetadata,
    capabilities: SourceCapabilities,
    state: SourceRuntimeState,
}

impl BackendAudioSource {
    pub fn new(
        backend: Box<dyn MediaBackend>,
        metadata: SourceMetadata,
        capabilities: SourceCapabilities,
    ) -> Self {
        Self {
            backend,
            metadata,
            capabilities,
            state: SourceRuntimeState::Idle,
        }
    }

    pub fn state(&self) -> SourceRuntimeState {
        self.state
    }
}

#[async_trait]
impl AudioSource for BackendAudioSource {
    async fn open(&mut self) -> Result<()> {
        self.state = SourceRuntimeState::Opening;
        self.state = SourceRuntimeState::Open;
        Ok(())
    }

    async fn read_packet(&mut self) -> Result<Option<EncodedPacket>> {
        if self.state != SourceRuntimeState::Open && self.state != SourceRuntimeState::Reading {
            return Err(DomainError::SourceNotOpen);
        }
        self.state = SourceRuntimeState::Reading;
        Ok(None)
    }

    async fn close(&mut self) -> Result<()> {
        self.state = SourceRuntimeState::Closed;
        Ok(())
    }

    fn metadata(&self) -> &SourceMetadata {
        &self.metadata
    }

    fn capabilities(&self) -> &SourceCapabilities {
        &self.capabilities
    }
}


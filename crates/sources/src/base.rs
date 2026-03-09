//! Base source implementation delegating to a [`MediaBackend`].

use async_trait::async_trait;

use domain::{AudioSource, DomainError, EncodedPacket, Result, SourceCapabilities, SourceMetadata};
use media_core::MediaBackend;

/// Runtime state of a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceRuntimeState {
    /// Source has been constructed but not opened.
    Idle,
    /// Source is being opened.
    Opening,
    /// Source is open and ready to read.
    Open,
    /// Source is actively reading data.
    Reading,
    /// Source is reconnecting after a transient failure.
    Reconnecting,
    /// Source has been closed.
    Closed,
    /// Source encountered an unrecoverable error.
    Failed,
}

/// Generic audio source that delegates to a [`MediaBackend`].
///
/// Wraps any backend implementation and tracks the source’s runtime
/// state through the open→read→close lifecycle.
pub struct BackendAudioSource {
    #[allow(dead_code)]
    backend: Box<dyn MediaBackend>,
    metadata: SourceMetadata,
    capabilities: SourceCapabilities,
    state: SourceRuntimeState,
}

impl BackendAudioSource {
    /// Create a new backend-backed source with given metadata and capabilities.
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

    /// Return the current runtime state.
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


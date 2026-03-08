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

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{PCMFrameBatch, SourceMetadata, SourceSpec};
    use media_core::MediaBackend;

    /// Minimal mock backend for testing.
    struct MockBackend;

    #[async_trait]
    impl MediaBackend for MockBackend {
        async fn open(&mut self, _spec: &SourceSpec) -> media_core::Result<()> {
            Ok(())
        }
        async fn read_frames(&mut self) -> media_core::Result<Option<PCMFrameBatch>> {
            Ok(None)
        }
        async fn probe(&self) -> media_core::Result<SourceMetadata> {
            Ok(SourceMetadata {
                source_id: "mock".into(),
                container_format: None,
                codec: None,
                sample_rate: None,
                channels: None,
                duration_ms: None,
            })
        }
        async fn close(&mut self) -> media_core::Result<()> {
            Ok(())
        }
    }

    fn make_source() -> BackendAudioSource {
        BackendAudioSource::new(
            Box::new(MockBackend),
            SourceMetadata {
                source_id: "test-src".into(),
                container_format: Some("wav".into()),
                codec: Some("pcm_s16le".into()),
                sample_rate: Some(16_000),
                channels: Some(1),
                duration_ms: Some(10_000),
            },
            SourceCapabilities {
                live: false,
                finite: true,
                seekable: true,
                reconnectable: false,
            },
        )
    }

    #[test]
    fn initial_state_is_idle() {
        let src = make_source();
        assert_eq!(src.state(), SourceRuntimeState::Idle);
    }

    #[tokio::test]
    async fn open_transitions_to_open() {
        let mut src = make_source();
        src.open().await.unwrap();
        assert_eq!(src.state(), SourceRuntimeState::Open);
    }

    #[tokio::test]
    async fn read_packet_after_open_returns_none() {
        let mut src = make_source();
        src.open().await.unwrap();
        let pkt = src.read_packet().await.unwrap();
        assert!(pkt.is_none());
        assert_eq!(src.state(), SourceRuntimeState::Reading);
    }

    #[tokio::test]
    async fn read_packet_before_open_returns_error() {
        let mut src = make_source();
        let result = src.read_packet().await;
        assert!(result.is_err());
        match result.unwrap_err() {
            DomainError::SourceNotOpen => {}
            other => panic!("expected SourceNotOpen, got: {other}"),
        }
    }

    #[tokio::test]
    async fn close_transitions_to_closed() {
        let mut src = make_source();
        src.open().await.unwrap();
        src.close().await.unwrap();
        assert_eq!(src.state(), SourceRuntimeState::Closed);
    }

    #[test]
    fn metadata_returns_correct_data() {
        let src = make_source();
        assert_eq!(src.metadata().source_id, "test-src");
        assert_eq!(src.metadata().sample_rate, Some(16_000));
    }

    #[test]
    fn capabilities_returns_correct_data() {
        let src = make_source();
        assert!(!src.capabilities().live);
        assert!(src.capabilities().finite);
        assert!(src.capabilities().seekable);
    }
}

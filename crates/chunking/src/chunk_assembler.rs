//! Assembles PCM frames into fixed-duration audio chunks.

use bytes::BytesMut;
use domain::{AudioChunk, PCMFrameBatch};

/// Assembles [`PCMFrameBatch`]es into fixed-duration [`AudioChunk`]s.
///
/// Frames are buffered until the accumulated duration reaches
/// `target_chunk_ms`, at which point a complete chunk is emitted.
pub struct ChunkAssembler {
    target_chunk_ms: u64,
    sequence_no: u64,
    buffer: BytesMut,
    start_time_ms: Option<u64>,
    last_end_time_ms: Option<u64>,
    sample_rate: u32,
    channels: u16,
    sample_format: String,
    session_id: String,
    source_uri: String,
}

impl ChunkAssembler {
    /// Create a new assembler targeting the given chunk duration.
    pub fn new(target_chunk_ms: u64) -> Self {
        Self {
            target_chunk_ms,
            sequence_no: 0,
            buffer: BytesMut::new(),
            start_time_ms: None,
            last_end_time_ms: None,
            sample_rate: 16_000,
            channels: 1,
            sample_format: "s16le".to_string(),
            session_id: String::new(),
            source_uri: String::new(),
        }
    }

    /// Create a new assembler with session context attached to every emitted chunk.
    pub fn with_context(target_chunk_ms: u64, session_id: String, source_uri: String) -> Self {
        Self {
            session_id,
            source_uri,
            ..Self::new(target_chunk_ms)
        }
    }

    /// Push a frame batch and optionally get back a completed chunk.
    pub fn push(&mut self, frames: PCMFrameBatch) -> Option<AudioChunk> {
        if self.start_time_ms.is_none() {
            self.start_time_ms = Some(frames.start_time_ms);
        }

        self.sample_rate = frames.sample_rate;
        self.channels = frames.channels;
        self.sample_format = frames.sample_format.clone();
        self.last_end_time_ms = Some(frames.end_time_ms);
        self.buffer.extend_from_slice(&frames.samples);

        let start = self.start_time_ms.unwrap_or(0);
        let end = self.last_end_time_ms.unwrap_or(start);

        if end.saturating_sub(start) < self.target_chunk_ms {
            return None;
        }

        let chunk = AudioChunk {
            chunk_id: format!("chunk-{}", self.sequence_no),
            session_id: self.session_id.clone(),
            source_uri: self.source_uri.clone(),
            samples: std::mem::take(&mut self.buffer).freeze(),
            sample_rate: self.sample_rate,
            channels: self.channels,
            sample_format: self.sample_format.clone(),
            start_time_ms: start,
            end_time_ms: end,
            sequence_no: self.sequence_no,
        };

        self.sequence_no += 1;
        self.start_time_ms = None;
        self.last_end_time_ms = None;

        Some(chunk)
    }

    /// Flush any remaining buffered data as a partial chunk.
    pub fn flush(&mut self) -> Option<AudioChunk> {
        if self.buffer.is_empty() {
            return None;
        }

        let start = self.start_time_ms.unwrap_or(0);
        let end = self.last_end_time_ms.unwrap_or(start);

        let chunk = AudioChunk {
            chunk_id: format!("chunk-{}", self.sequence_no),
            session_id: self.session_id.clone(),
            source_uri: self.source_uri.clone(),
            samples: std::mem::take(&mut self.buffer).freeze(),
            sample_rate: self.sample_rate,
            channels: self.channels,
            sample_format: self.sample_format.clone(),
            start_time_ms: start,
            end_time_ms: end,
            sequence_no: self.sequence_no,
        };

        self.sequence_no += 1;
        self.start_time_ms = None;
        self.last_end_time_ms = None;

        Some(chunk)
    }
}


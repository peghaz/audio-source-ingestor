//! Audio data containers at various pipeline stages.
//!
//! Data flows through the system as:
//! [`EncodedPacket`] → (decode) → [`PCMFrameBatch`] → (chunk) → [`AudioChunk`]

use bytes::Bytes;

/// A compressed audio packet read from a media source.
#[derive(Debug, Clone)]
pub struct EncodedPacket {
    /// Raw encoded bytes (e.g. AAC, Opus, MP3 frame).
    pub payload: Bytes,
    /// Presentation timestamp in milliseconds, if available.
    pub pts_ms: Option<u64>,
    /// `true` when this is the final packet in the stream.
    pub end_of_stream: bool,
}

/// A batch of decoded PCM audio frames.
#[derive(Debug, Clone)]
pub struct PCMFrameBatch {
    /// Raw PCM sample bytes.
    pub samples: Bytes,
    /// Sample rate in Hz (e.g. 16 000).
    pub sample_rate: u32,
    /// Number of audio channels.
    pub channels: u16,
    /// Sample format identifier (e.g. `"s16le"`).
    pub sample_format: String,
    /// Number of frames in this batch.
    pub frame_count: usize,
    /// Start timestamp in milliseconds relative to stream start.
    pub start_time_ms: u64,
    /// End timestamp in milliseconds relative to stream start.
    pub end_time_ms: u64,
}

/// A fixed-duration audio chunk ready for downstream consumers (ASR, etc.).
#[derive(Debug, Clone)]
pub struct AudioChunk {
    /// Unique chunk identifier (e.g. `"chunk-42"`).
    pub chunk_id: String,
    /// Session that produced this chunk.
    pub session_id: String,
    /// URI or path of the audio source.
    pub source_uri: String,
    /// Raw PCM sample bytes.
    pub samples: Bytes,
    /// Sample rate in Hz.
    pub sample_rate: u32,
    /// Number of audio channels.
    pub channels: u16,
    /// Sample format identifier.
    pub sample_format: String,
    /// Start timestamp in milliseconds.
    pub start_time_ms: u64,
    /// End timestamp in milliseconds.
    pub end_time_ms: u64,
    /// Monotonically increasing sequence number within a session.
    pub sequence_no: u64,
}


//! Core domain types for the audio processing platform.
//!
//! This crate defines the shared vocabulary used by every other crate in the
//! workspace: audio data representations, source specifications, session
//! lifecycle states, error types, and the [`AudioSource`] trait.
//!
//! # Modules
//!
//! | Module | Purpose |
//! |---|---|
//! | [`audio_chunk`] | Raw and decoded audio data containers |
//! | [`audio_source`] | [`AudioSource`] trait for reading encoded packets |
//! | [`errors`] | Domain-level error types |
//! | [`ids`] | Strongly-typed identifiers ([`SessionId`]) |
//! | [`session`] | Session lifecycle state machine |
//! | [`source_capabilities`] | Capability descriptors for audio sources |
//! | [`source_metadata`] | Metadata extracted from media probes |
//! | [`source_spec`] | Source specification (file, HTTP, RTSP, HLS, device) |

pub mod audio_chunk;
pub mod audio_source;
pub mod errors;
pub mod ids;
pub mod session;
pub mod source_capabilities;
pub mod source_metadata;
pub mod source_spec;

pub use audio_chunk::{AudioChunk, EncodedPacket, PCMFrameBatch};
pub use audio_source::AudioSource;
pub use errors::{DomainError, Result};
pub use ids::SessionId;
pub use session::{SessionState, SessionStatus};
pub use source_capabilities::SourceCapabilities;
pub use source_metadata::SourceMetadata;
pub use source_spec::{SourceSpec, SourceType};

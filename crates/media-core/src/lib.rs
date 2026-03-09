//! Media backend abstraction layer.
//!
//! Defines the traits that concrete media backends (GStreamer, FFmpeg) must
//! implement. This keeps backend-specific dependencies out of the domain and
//! source crates.
//!
//! # Key traits
//!
//! * [`MediaBackend`] — open / read-frames / probe / close lifecycle
//! * [`Decoder`] — decode encoded packets into PCM frame batches
//! * [`MediaProbe`] — extract metadata without full decoding
//! * [`AudioNormalizer`] — in-place audio normalization step

pub mod backend;
pub mod decoder;
pub mod errors;
pub mod normalizer;
pub mod probe;

pub use backend::MediaBackend;
pub use decoder::Decoder;
pub use errors::{MediaError, Result};
pub use normalizer::{AudioNormalizer, NormalizationPipeline, PassthroughNormalizer};
pub use probe::MediaProbe;

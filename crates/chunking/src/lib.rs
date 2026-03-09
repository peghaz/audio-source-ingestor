//! Audio chunking — assembles PCM frames into fixed-duration chunks.
//!
//! Sits between the media backend and the processing pipeline.  Decoded
//! [`domain::PCMFrameBatch`]es are accumulated by a [`ChunkAssembler`] and
//! emitted as [`domain::AudioChunk`]s according to a [`ChunkPolicy`].
//!
//! Additional utilities:
//! * [`JitterBuffer`] — reorder out-of-order frames from network sources
//! * [`BackpressureController`] — signal when downstream cannot keep up

pub mod backpressure;
pub mod chunk_assembler;
pub mod chunk_policy;
pub mod jitter_buffer;

pub use backpressure::BackpressureController;
pub use chunk_assembler::ChunkAssembler;
pub use chunk_policy::ChunkPolicy;
pub use jitter_buffer::JitterBuffer;

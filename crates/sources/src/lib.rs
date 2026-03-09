//! Audio source implementations and utilities.
//!
//! This crate bridges the abstract [`domain::AudioSource`] trait with
//! concrete media backends via [`BackendAudioSource`].  It also provides
//! source-specific adapters, a factory, health monitoring, and reconnection
//! logic for resilient streaming.
//!
//! # Key types
//!
//! * [`BackendAudioSource`] — generic source backed by any [`media_core::MediaBackend`]
//! * [`AudioSourceFactory`] — creates sources from a [`domain::SourceSpec`]
//! * [`Reconnector`] — exponential back-off reconnection policy
//! * [`HealthStatus`] — runtime health indicator

pub mod base;
pub mod device_source;
pub mod factory;
pub mod ffmpeg_process;
pub mod file_source;
pub mod health;
pub mod hls_source;
pub mod http_source;
pub mod reconnect;
pub mod rtsp_source;

pub use base::{BackendAudioSource, SourceRuntimeState};
pub use factory::{AudioSourceBox, AudioSourceFactory};
pub use ffmpeg_process::FfmpegProcessSource;
pub use health::HealthStatus;
pub use reconnect::Reconnector;

//! FFmpeg-based [`media_core::MediaBackend`] implementation.
//!
//! Provides a secondary media backend using the `ffmpeg-next` bindings.
//! This crate requires FFmpeg system libraries to be installed.
//!
//! # Requires
//!
//! Install FFmpeg development libraries:
//! - **Debian/Ubuntu**: `sudo apt install libavutil-dev libavformat-dev libavcodec-dev libswresample-dev`
//! - **Fedora**: `sudo dnf install ffmpeg-free-devel`
//! - **Arch**: `sudo pacman -S ffmpeg`

pub mod backend;
pub mod decode;
pub mod errors;
pub mod probe;
pub mod resample;

pub use backend::FfmpegBackend;
pub use decode::FfmpegDecoder;
pub use errors::FfmpegError;
pub use probe::FfmpegProbe;
pub use resample::Resampler;

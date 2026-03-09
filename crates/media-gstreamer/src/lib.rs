//! GStreamer-based [`media_core::MediaBackend`] implementation.
//!
//! Primary media backend using GStreamer's pipeline model.
//! Dynamically constructs pipelines with `decodebin`, `audioconvert`,
//! and `appsink` to produce normalized PCM output.
//!
//! # Requires
//!
//! Install GStreamer development libraries:
//! - **Debian/Ubuntu**: `sudo apt install libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev`
//! - **Fedora**: `sudo dnf install gstreamer1-devel gstreamer1-plugins-base-devel`
//! - **Arch**: `sudo pacman -S gstreamer gst-plugins-base`

pub mod appsink_bridge;
pub mod backend;
pub mod bus_watch;
pub mod caps;
pub mod decode;
pub mod errors;
pub mod pipeline_builder;
pub mod probe;

pub use backend::GstreamerBackend;
pub use decode::GstreamerDecoder;
pub use errors::GstreamerError;
pub use pipeline_builder::PipelineBuilder;
pub use probe::GstreamerProbe;

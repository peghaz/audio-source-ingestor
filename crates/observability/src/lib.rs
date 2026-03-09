//! Observability primitives: tracing, logging, metrics, and correlation IDs.
//!
//! Call [`init()`] once at application start to set up the global
//! [`tracing`] subscriber with `RUST_LOG` environment-filter support.

pub mod correlation;
pub mod logging;
pub mod metrics;
pub mod tracing_init;

pub use metrics::MetricsCollector;
pub use tracing_init::init;

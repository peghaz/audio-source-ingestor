//! Session orchestration and lifecycle management.
//!
//! Coordinates the end-to-end flow for audio ingestion sessions:
//!
//! 1. A [`SessionManager`] creates and tracks [`IngestionSession`]s.
//! 2. Each session spawns an [`IngestionWorker`] that runs the
//!    read → decode → normalize → chunk → dispatch loop.
//! 3. A [`Scheduler`] enforces concurrency limits.
//! 4. [`ShutdownSignal`] coordinates graceful shutdown.

pub mod ingestion_session;
pub mod scheduler;
pub mod session_manager;
pub mod shutdown;
pub mod worker;

pub use ingestion_session::IngestionSession;
pub use scheduler::Scheduler;
pub use session_manager::{PipelineConfig, SessionManager};
pub use shutdown::ShutdownSignal;
pub use worker::IngestionWorker;

//! Dependency injection composition root.

use std::sync::Arc;

use orchestration::SessionManager;
use tokio::sync::Mutex;

/// Wire up all dependencies (DI composition root).
pub fn create_shared_state() -> api::SharedState {
    Arc::new(Mutex::new(SessionManager::new()))
}

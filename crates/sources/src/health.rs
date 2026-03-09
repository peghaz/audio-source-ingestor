//! Runtime health monitoring for sources.

use serde::{Deserialize, Serialize};

/// Runtime health status for a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HealthStatus {
    /// Source is operating normally.
    Healthy,
    /// Source has experienced transient issues but is still functional.
    Degraded,
    /// Source has failed and is not producing data.
    Unhealthy,
}


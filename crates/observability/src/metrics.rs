//! Metrics collection facade.

/// Metrics facade (stub).
///
/// In a real implementation this integrates with Prometheus,
/// OpenTelemetry, or a similar metrics backend.
pub struct MetricsCollector;

impl MetricsCollector {
    /// Create a new collector instance.
    pub fn new() -> Self {
        Self
    }

    /// Increment a named counter.
    pub fn increment(&self, name: &str) {
        tracing::trace!(metric = %name, "counter increment");
    }

    /// Record a latency measurement in milliseconds.
    pub fn record_latency(&self, name: &str, value_ms: u64) {
        tracing::trace!(metric = %name, value_ms, "latency recorded");
    }

    /// Record a gauge value.
    pub fn record_gauge(&self, name: &str, value: f64) {
        tracing::trace!(metric = %name, value, "gauge recorded");
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

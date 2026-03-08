/// Metrics facade (stub).
///
/// In a real implementation this would integrate with Prometheus,
/// OpenTelemetry, or a similar metrics backend.
pub struct MetricsCollector;

impl MetricsCollector {
    pub fn new() -> Self {
        Self
    }

    pub fn increment(&self, name: &str) {
        tracing::trace!(metric = %name, "counter increment");
    }

    pub fn record_latency(&self, name: &str, value_ms: u64) {
        tracing::trace!(metric = %name, value_ms, "latency recorded");
    }

    pub fn record_gauge(&self, name: &str, value: f64) {
        tracing::trace!(metric = %name, value, "gauge recorded");
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

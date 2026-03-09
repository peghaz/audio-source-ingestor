//! Correlation IDs for distributed tracing.

/// Correlation ID utilities for request/session tracing (stub).
///
/// Generates and propagates correlation IDs through tracing spans.
pub fn new_correlation_id() -> String {
    format!("corr-{}", std::process::id())
}

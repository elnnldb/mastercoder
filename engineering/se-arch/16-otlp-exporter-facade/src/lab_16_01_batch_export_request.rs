//! Lab 16-01 — Span/metric batch → OTLP-like export request + retry/backoff gate
//!
//! **WHY:** Exporters turn in-process batches into outbound requests with retry policy.
//! **WORKED EXAMPLE:** Two spans + one metric → JSON-ish payload; backoff gates retries.
//! **HARD MODE:** Wipe; rebuild `ExportRequest::from_batch` and `RetryGate::allow`.
//!
//! **FIDELITY:** Teaching sketch — not wire-compatible with real OTLP protobuf/gRPC.

use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpanRecord {
    pub name: String,
    pub trace_id_hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetricPoint {
    pub name: String,
    pub value: i64,
}

#[derive(Debug, Clone, Default)]
pub struct TelemetryBatch {
    pub spans: Vec<SpanRecord>,
    pub metrics: Vec<MetricPoint>,
}

/// OTLP-like JSON/protobuf-ish export request (host façade).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportRequest {
    pub resource: String,
    pub body_json: String,
    pub item_count: usize,
}

impl ExportRequest {
    pub fn from_batch(resource: impl Into<String>, batch: &TelemetryBatch) -> Self {
        let mut parts = Vec::new();
        for s in &batch.spans {
            parts.push(format!(
                r#"{{"type":"span","name":"{}","trace_id":"{}"}}"#,
                s.name, s.trace_id_hex
            ));
        }
        for m in &batch.metrics {
            parts.push(format!(
                r#"{{"type":"metric","name":"{}","value":{}}}"#,
                m.name, m.value
            ));
        }
        let body_json = format!("[{}]", parts.join(","));
        Self {
            resource: resource.into(),
            body_json,
            item_count: batch.spans.len() + batch.metrics.len(),
        }
    }
}

/// Simple retry/backoff gate: allow attempt if delay for attempt_n is ready.
#[derive(Debug, Clone, Copy)]
pub struct RetryGate {
    pub max_attempts: u32,
    pub base_backoff_ms: u64,
}

impl RetryGate {
    pub fn backoff_for(self, attempt_n: u32) -> Duration {
        // attempt 0 → 0, attempt 1 → base, attempt 2 → 2*base, …
        let factor = if attempt_n == 0 { 0 } else { 1u64 << (attempt_n.min(8) - 1) };
        Duration::from_millis(self.base_backoff_ms.saturating_mul(factor))
    }

    pub fn allow(self, attempt_n: u32) -> bool {
        attempt_n < self.max_attempts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_to_export_request() {
        let batch = TelemetryBatch {
            spans: vec![
                SpanRecord {
                    name: "http".into(),
                    trace_id_hex: "aabb".into(),
                },
                SpanRecord {
                    name: "db".into(),
                    trace_id_hex: "ccdd".into(),
                },
            ],
            metrics: vec![MetricPoint {
                name: "req".into(),
                value: 3,
            }],
        };
        let req = ExportRequest::from_batch("svc/api", &batch);
        assert_eq!(req.resource, "svc/api");
        assert_eq!(req.item_count, 3);
        assert!(req.body_json.contains(r#""type":"span""#));
        assert!(req.body_json.contains(r#""type":"metric""#));
        assert!(req.body_json.contains("http"));
        assert!(req.body_json.contains(r#""value":3"#));
    }

    #[test]
    fn retry_backoff_gate() {
        let g = RetryGate {
            max_attempts: 3,
            base_backoff_ms: 100,
        };
        assert!(g.allow(0));
        assert!(g.allow(2));
        assert!(!g.allow(3));
        assert_eq!(g.backoff_for(0), Duration::from_millis(0));
        assert_eq!(g.backoff_for(1), Duration::from_millis(100));
        assert_eq!(g.backoff_for(2), Duration::from_millis(200));
    }
}

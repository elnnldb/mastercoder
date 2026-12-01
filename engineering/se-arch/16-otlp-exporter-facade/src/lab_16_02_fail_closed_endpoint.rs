//! Lab 16-02 — Fail-closed when collector endpoint missing
//!
//! **WHY:** Silent drop of telemetry hides outages; missing endpoint must refuse export.
//! **WORKED EXAMPLE:** Empty/None endpoint → Err; valid URL → Ok(export stub).
//! **HARD MODE:** Wipe; rebuild `Exporter::export` fail-closed path.
//!
//! **FIDELITY:** Teaching sketch — no real network I/O.

use crate::lab_16_01_batch_export_request::{ExportRequest, TelemetryBatch};

#[derive(Debug, Clone)]
pub struct ExporterConfig {
    pub endpoint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportError {
    MissingEndpoint,
}

#[derive(Debug, Clone)]
pub struct Exporter {
    pub config: ExporterConfig,
}

impl Exporter {
    pub fn export(&self, resource: &str, batch: &TelemetryBatch) -> Result<ExportRequest, ExportError> {
        let ep = self
            .config
            .endpoint
            .as_ref()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .ok_or(ExportError::MissingEndpoint)?;
        let mut req = ExportRequest::from_batch(resource, batch);
        // Stamp destination into resource path for the façade (sketch).
        req.resource = format!("{ep}#{resource}");
        Ok(req)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_16_01_batch_export_request::{MetricPoint, SpanRecord};

    fn sample_batch() -> TelemetryBatch {
        TelemetryBatch {
            spans: vec![SpanRecord {
                name: "x".into(),
                trace_id_hex: "01".into(),
            }],
            metrics: vec![MetricPoint {
                name: "y".into(),
                value: 1,
            }],
        }
    }

    #[test]
    fn fail_closed_missing_endpoint() {
        let ex = Exporter {
            config: ExporterConfig { endpoint: None },
        };
        assert_eq!(
            ex.export("svc", &sample_batch()).unwrap_err(),
            ExportError::MissingEndpoint
        );

        let ex_empty = Exporter {
            config: ExporterConfig {
                endpoint: Some("  ".into()),
            },
        };
        assert_eq!(
            ex_empty.export("svc", &sample_batch()).unwrap_err(),
            ExportError::MissingEndpoint
        );
    }

    #[test]
    fn export_ok_with_endpoint() {
        let ex = Exporter {
            config: ExporterConfig {
                endpoint: Some("https://collector.example/v1/traces".into()),
            },
        };
        let req = ex.export("svc/api", &sample_batch()).unwrap();
        assert!(req.resource.starts_with("https://collector.example/v1/traces#"));
        assert_eq!(req.item_count, 2);
    }
}

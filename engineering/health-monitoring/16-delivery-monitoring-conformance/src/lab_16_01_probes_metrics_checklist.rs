//! Lab 16-01 — Probes + metrics checklist
//!
//! **WHY:** Delivery needs both probe contracts and metrics exposition.
//! **WORKED EXAMPLE:** Checklist items for probes + metrics.
//! **HARD MODE:** Wipe; rebuild ProbeMetricsChecklist.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProbeMetricsChecklist {
    pub has_liveness: bool,
    pub has_readiness: bool,
    pub has_metrics_endpoint: bool,
    pub has_golden_signal_metrics: bool,
}

impl ProbeMetricsChecklist {
    pub fn all_pass(&self) -> bool {
        self.has_liveness
            && self.has_readiness
            && self.has_metrics_endpoint
            && self.has_golden_signal_metrics
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fails_when_incomplete() {
        let c = ProbeMetricsChecklist {
            has_liveness: true,
            has_readiness: true,
            has_metrics_endpoint: false,
            has_golden_signal_metrics: true,
        };
        assert!(!c.all_pass());
    }

    #[test]
    fn passes_when_complete() {
        let c = ProbeMetricsChecklist {
            has_liveness: true,
            has_readiness: true,
            has_metrics_endpoint: true,
            has_golden_signal_metrics: true,
        };
        assert!(c.all_pass());
    }
}

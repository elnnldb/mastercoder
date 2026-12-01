//! Lab 13-02 — canary gate
//!
//! **WHY:** Failing canary metrics block full rollout.
//! **WORKED EXAMPLE:** Promote only when within threshold.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


use crate::lab_13_01_metrics_threshold::{within_threshold, Metrics, Threshold};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanaryDecision {
    Promote,
    Hold,
}

pub fn canary_gate(m: Metrics, t: Threshold) -> CanaryDecision {
    if within_threshold(m, t) {
        CanaryDecision::Promote
    } else {
        CanaryDecision::Hold
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hold_on_bad_metrics() {
        let t = Threshold { max_error: 0.01, max_p99_ms: 200.0 };
        assert_eq!(
            canary_gate(Metrics { error_rate: 0.02, p99_ms: 100.0 }, t),
            CanaryDecision::Hold
        );
        assert_eq!(
            canary_gate(Metrics { error_rate: 0.0, p99_ms: 100.0 }, t),
            CanaryDecision::Promote
        );
    }
}


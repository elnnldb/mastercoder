//! Lab 13-02 — Fail build on HIGH
//!
//! **WHY:** Pipeline policy: HIGH/CRITICAL findings fail the build even if "warn" gates pass.
//! **WORKED EXAMPLE:** Medium-only → green; one High → red.
//! **HARD MODE:** Rebuild policy from threshold enum.
//! DEFENSIVE ONLY.

use crate::lab_13_01_gate_aggregator::{aggregate, GateResult, Severity};

pub fn build_allowed(gates: &[GateResult]) -> bool {
    let (all_passed, highest) = aggregate(gates);
    all_passed && highest < Severity::High
}

pub fn sample_failing_pipeline() -> Vec<GateResult> {
    vec![
        GateResult {
            name: "sast",
            passed: true,
            highest: Severity::High,
        },
        GateResult {
            name: "secrets",
            passed: true,
            highest: Severity::None,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn medium_ok() {
        let gates = [GateResult {
            name: "sast",
            passed: true,
            highest: Severity::Medium,
        }];
        assert!(build_allowed(&gates));
    }

    #[test]
    fn high_fails_build() {
        assert!(!build_allowed(&sample_failing_pipeline()));
    }

    #[test]
    fn failed_gate_blocks() {
        let gates = [GateResult {
            name: "secrets",
            passed: false,
            highest: Severity::Low,
        }];
        assert!(!build_allowed(&gates));
    }
}

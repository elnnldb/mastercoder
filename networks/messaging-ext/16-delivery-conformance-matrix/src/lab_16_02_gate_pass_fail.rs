//! Lab 16-02 — Conformance gate pass/fail
//!
//! **WHY:** Capstone delivery uses a binary gate from checklist + caps policy.
//! **WORKED EXAMPLE:** Pass only if full coverage and fail-closed policy on.
//! **HARD MODE:** Wipe; rebuild gate.

use crate::lab_16_01_coverage_checklist::{coverage_ratio, missing, REQUIRED};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    Pass,
    Fail,
}

pub fn evaluate(covered: &[&str], fail_closed_caps: bool) -> Gate {
    if !fail_closed_caps {
        return Gate::Fail;
    }
    if !missing(covered).is_empty() {
        return Gate::Fail;
    }
    if (coverage_ratio(covered) - 1.0).abs() > f64::EPSILON {
        return Gate::Fail;
    }
    Gate::Pass
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_only_when_complete() {
        assert_eq!(evaluate(REQUIRED, true), Gate::Pass);
        assert_eq!(evaluate(REQUIRED, false), Gate::Fail);
        assert_eq!(evaluate(&["smtp"], true), Gate::Fail);
    }
}

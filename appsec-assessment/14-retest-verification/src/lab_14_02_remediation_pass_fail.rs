//! Lab 14-02 — Remediation pass/fail
//!
//! **WHY:** Each retest item resolves to Pass, Fail, or NotRetested with notes.
//! **WORKED EXAMPLE:** aggregate open fails for program tracking.
//! **HARD MODE:** Wipe; rebuild result aggregation.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetestResult {
    Pass,
    Fail,
    NotRetested,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetestOutcome {
    pub finding_id: String,
    pub result: RetestResult,
    pub notes: String,
}

pub fn open_failures(outcomes: &[RetestOutcome]) -> Vec<&RetestOutcome> {
    outcomes
        .iter()
        .filter(|o| o.result == RetestResult::Fail)
        .collect()
}

pub fn pass_rate(outcomes: &[RetestOutcome]) -> f64 {
    if outcomes.is_empty() {
        return 0.0;
    }
    let tested: Vec<_> = outcomes
        .iter()
        .filter(|o| o.result != RetestResult::NotRetested)
        .collect();
    if tested.is_empty() {
        return 0.0;
    }
    let passes = tested
        .iter()
        .filter(|o| o.result == RetestResult::Pass)
        .count();
    passes as f64 / tested.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregates() {
        let outs = vec![
            RetestOutcome {
                finding_id: "F-1".into(),
                result: RetestResult::Pass,
                notes: "CSP present".into(),
            },
            RetestOutcome {
                finding_id: "F-2".into(),
                result: RetestResult::Fail,
                notes: "policy still missing".into(),
            },
            RetestOutcome {
                finding_id: "F-3".into(),
                result: RetestResult::NotRetested,
                notes: "".into(),
            },
        ];
        assert_eq!(open_failures(&outs).len(), 1);
        assert!((pass_rate(&outs) - 0.5).abs() < f64::EPSILON);
    }
}

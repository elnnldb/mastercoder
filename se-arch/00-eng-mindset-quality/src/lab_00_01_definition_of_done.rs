//! Lab 00-01 — Definition of Done
//!
//! **WHY:** "Done" without quality gates ships bugs. Codify DoD as checkable criteria.
//! **WORKED EXAMPLE:** unit tests, review, docs, observability — all must pass.
//! **HARD MODE:** blank and rebuild in 48h.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DodCriterion {
    pub name: &'static str,
    pub required: bool,
}

pub const DEFAULT_DOD: &[DodCriterion] = &[
    DodCriterion { name: "unit_tests_green", required: true },
    DodCriterion { name: "peer_review", required: true },
    DodCriterion { name: "docs_updated", required: true },
    DodCriterion { name: "metrics_or_logs", required: true },
    DodCriterion { name: "changelog", required: false },
];

pub fn is_done(satisfied: &[&str], criteria: &[DodCriterion]) -> bool {
    criteria
        .iter()
        .filter(|c| c.required)
        .all(|c| satisfied.contains(&c.name))
}

pub fn missing(satisfied: &[&str], criteria: &[DodCriterion]) -> Vec<&'static str> {
    criteria
        .iter()
        .filter(|c| c.required && !satisfied.contains(&c.name))
        .map(|c| c.name)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_not_done() {
        assert!(!is_done(&["unit_tests_green"], DEFAULT_DOD));
        assert!(missing(&["unit_tests_green"], DEFAULT_DOD).contains(&"peer_review"));
    }

    #[test]
    fn all_required_done() {
        let sat: Vec<_> = DEFAULT_DOD.iter().filter(|c| c.required).map(|c| c.name).collect();
        assert!(is_done(&sat, DEFAULT_DOD));
        assert!(missing(&sat, DEFAULT_DOD).is_empty());
    }
}

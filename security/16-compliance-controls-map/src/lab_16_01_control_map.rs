//! Lab 16-01 — Control → evidence map
//!
//! **WHY:** Compliance needs mapped evidence, not vibes.
//! **WORKED EXAMPLE:** access_control → RBAC tests + access reviews.
//! **HARD MODE:** Rebuild control catalog.
//! DEFENSIVE ONLY.

use std::collections::{HashMap, HashSet};

pub fn controls() -> HashMap<&'static str, HashSet<&'static str>> {
    HashMap::from([
        (
            "access_control",
            HashSet::from(["rbac_tests", "access_review"]),
        ),
        (
            "encryption",
            HashSet::from(["tls_policy", "at_rest_config"]),
        ),
        (
            "logging",
            HashSet::from(["audit_log", "redaction_tests"]),
        ),
        (
            "sdlc",
            HashSet::from(["security_gates", "dependency_scan"]),
        ),
    ])
}

pub fn evidence_for(control: &str) -> HashSet<&'static str> {
    controls().get(control).cloned().unwrap_or_default()
}

pub fn controls_covering(evidence: &str) -> HashSet<&'static str> {
    controls()
        .into_iter()
        .filter(|(_, ev)| ev.contains(evidence))
        .map(|(c, _)| c)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map() {
        assert!(evidence_for("access_control").contains("rbac_tests"));
        assert!(controls_covering("rbac_tests").contains("access_control"));
    }
}

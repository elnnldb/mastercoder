//! Lab 07-02 — Component max severity
//!
//! **WHY:** Component posture is the worst finding on that package.
//! **WORKED EXAMPLE:** Max Severity across findings for a component key.
//! **HARD MODE:** Wipe; rebuild max_severity.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

use crate::lab_07_01_score_to_severity::Severity;

pub fn max_severity(findings: &[Severity]) -> Severity {
    findings.iter().copied().max().unwrap_or(Severity::None)
}

pub fn max_by_component(rows: &[(&str, Severity)], component: &str) -> Severity {
    max_severity(
        &rows
            .iter()
            .filter(|(c, _)| *c == component)
            .map(|(_, s)| *s)
            .collect::<Vec<_>>(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_worst() {
        assert_eq!(
            max_severity(&[Severity::Low, Severity::Critical, Severity::Medium]),
            Severity::Critical
        );
        let rows = [("serde", Severity::Low), ("serde", Severity::High), ("npm", Severity::Critical)];
        assert_eq!(max_by_component(&rows, "serde"), Severity::High);
        assert_eq!(max_by_component(&rows, "missing"), Severity::None);
    }
}

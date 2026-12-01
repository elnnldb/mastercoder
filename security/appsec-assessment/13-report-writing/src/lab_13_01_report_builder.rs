//! Lab 13-01 — Structured report builder
//!
//! **WHY:** Reports are structured products: scope, findings, severity counts, retest plan.
//! **WORKED EXAMPLE:** build Report from engagement meta + finding summaries.
//! **HARD MODE:** Wipe; rebuild Report builder + counts.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindingSummary {
    pub id: String,
    pub title: String,
    pub severity: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub engagement: String,
    pub scope_summary: String,
    pub findings: Vec<FindingSummary>,
    pub methodology: String,
}

impl Report {
    pub fn new(engagement: &str, scope_summary: &str) -> Self {
        Self {
            engagement: engagement.into(),
            scope_summary: scope_summary.into(),
            findings: Vec::new(),
            methodology: "PTES-like phases with RoE gate".into(),
        }
    }

    pub fn add_finding(&mut self, f: FindingSummary) {
        self.findings.push(f);
    }

    pub fn count_by_severity(&self, sev: &str) -> usize {
        self.findings.iter().filter(|f| f.severity == sev).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_with_counts() {
        let mut r = Report::new("Acme Q1", "api.example.test");
        r.add_finding(FindingSummary {
            id: "F-1".into(),
            title: "Missing CSP".into(),
            severity: "Medium".into(),
        });
        r.add_finding(FindingSummary {
            id: "F-2".into(),
            title: "Authz gap on role change".into(),
            severity: "High".into(),
        });
        assert_eq!(r.count_by_severity("High"), 1);
        assert_eq!(r.count_by_severity("Medium"), 1);
        assert!(r.methodology.contains("RoE"));
    }
}

//! Lab 05-01 — Finding schema
//!
//! **WHY:** Consistent finding records enable remediation tracking and reporting.
//! **WORKED EXAMPLE:** Finding with title, severity, evidence stub, remediation.
//! **HARD MODE:** Wipe; rebuild Finding + severity ordering.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Informational,
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub id: String,
    pub title: String,
    pub severity: Severity,
    pub owasp_code: String,
    pub evidence_stub: String,
    pub remediation: String,
}

pub fn sample_finding() -> Finding {
    Finding {
        id: "F-001".into(),
        title: "Missing Content-Security-Policy header".into(),
        severity: Severity::Medium,
        owasp_code: "A05".into(),
        evidence_stub: "fixture HTTP response /index lacks CSP".into(),
        remediation: "Add CSP header with restrictive default-src on all HTML responses".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_fields() {
        let f = sample_finding();
        assert_eq!(f.id, "F-001");
        assert_eq!(f.severity, Severity::Medium);
        assert!(!f.remediation.is_empty());
        assert!(!f.evidence_stub.is_empty());
    }

    #[test]
    fn severity_order() {
        assert!(Severity::Critical > Severity::High);
        assert!(Severity::Low > Severity::Informational);
    }
}

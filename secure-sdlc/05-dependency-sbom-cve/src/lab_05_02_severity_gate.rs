//! Lab 05-02 — CVE severity release gate
//!
//! **WHY:** Release fails closed on HIGH/CRITICAL dependency CVEs.
//! **WORKED EXAMPLE:** CRITICAL on transitive crate → may_release=false.
//! **HARD MODE:** Rebuild gate from severity policy table.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    None,
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone)]
pub struct Vuln {
    pub component: String,
    pub cve: String,
    pub severity: Severity,
}

pub fn parse_severity(s: &str) -> Severity {
    match s.to_ascii_lowercase().as_str() {
        "low" => Severity::Low,
        "medium" | "med" => Severity::Medium,
        "high" => Severity::High,
        "critical" | "crit" => Severity::Critical,
        _ => Severity::None,
    }
}

pub fn blocking(vulns: &[Vuln], threshold: Severity) -> Vec<&Vuln> {
    vulns.iter().filter(|v| v.severity >= threshold).collect()
}

pub fn may_release(vulns: &[Vuln]) -> bool {
    blocking(vulns, Severity::High).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn medium_ok() {
        let v = [Vuln {
            component: "foo".into(),
            cve: "CVE-1".into(),
            severity: Severity::Medium,
        }];
        assert!(may_release(&v));
    }

    #[test]
    fn high_blocks() {
        let v = [Vuln {
            component: "bar".into(),
            cve: "CVE-2".into(),
            severity: parse_severity("HIGH"),
        }];
        assert!(!may_release(&v));
        assert_eq!(blocking(&v, Severity::High).len(), 1);
    }
}

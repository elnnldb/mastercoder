//! Lab 08-01 — Severity rank
//!
//! **WHY:** SLA and prioritization need a total order on severities.
//! **WORKED EXAMPLE:** Severity enum + rank helper.
//! **HARD MODE:** Wipe; rebuild Severity + rank.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Critical = 4,
}

pub fn severity_rank(s: Severity) -> u8 {
    s as u8
}

pub fn parse_severity(s: &str) -> Option<Severity> {
    match s.trim().to_ascii_lowercase().as_str() {
        "info" | "informational" => Some(Severity::Info),
        "low" => Some(Severity::Low),
        "medium" => Some(Severity::Medium),
        "high" => Some(Severity::High),
        "critical" => Some(Severity::Critical),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks() {
        assert!(Severity::Critical > Severity::High);
        assert_eq!(severity_rank(Severity::High), 3);
        assert_eq!(parse_severity("CRITICAL"), Some(Severity::Critical));
    }
}

//! Lab 08-02 — Critical/High SLA deadlines
//!
//! **WHY:** Enterprise VA programs bind severity to remediation day budgets.
//! **WORKED EXAMPLE:** sla_days + deadline_from (day offsets as data).
//! **HARD MODE:** Wipe; rebuild sla_days / is_overdue.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use crate::lab_08_01_severity_rank::Severity;

/// Day budget from severity (program policy sketch).
pub fn sla_days(sev: Severity) -> Option<u32> {
    match sev {
        Severity::Critical => Some(7),
        Severity::High => Some(30),
        Severity::Medium => Some(90),
        Severity::Low => Some(180),
        Severity::Info => None,
    }
}

pub fn is_overdue(sev: Severity, age_days: u32) -> bool {
    match sla_days(sev) {
        Some(limit) => age_days > limit,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn critical_high_budgets() {
        assert_eq!(sla_days(Severity::Critical), Some(7));
        assert_eq!(sla_days(Severity::High), Some(30));
        assert!(is_overdue(Severity::Critical, 8));
        assert!(!is_overdue(Severity::High, 30));
        assert!(!is_overdue(Severity::Info, 999));
    }
}

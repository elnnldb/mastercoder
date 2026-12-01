//! Lab 09-01 — Scan job states
//!
//! **WHY:** Scanner IR tracks jobs through queued → running → completed|failed.
//! **WORKED EXAMPLE:** ScanJobState enum + terminal check.
//! **HARD MODE:** Wipe; rebuild ScanJobState.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanJobState {
    Queued,
    Running,
    Completed,
    Failed,
}

pub fn is_terminal(s: ScanJobState) -> bool {
    matches!(s, ScanJobState::Completed | ScanJobState::Failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_flags() {
        assert!(!is_terminal(ScanJobState::Queued));
        assert!(!is_terminal(ScanJobState::Running));
        assert!(is_terminal(ScanJobState::Completed));
        assert!(is_terminal(ScanJobState::Failed));
    }
}

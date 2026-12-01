//! Lab 16-01 — Scan schedule cadence
//!
//! **WHY:** Continuous VA needs an explicit cadence (daily/weekly/monthly).
//! **WORKED EXAMPLE:** Cadence enum + due check from last_run_day.
//! **HARD MODE:** Wipe; rebuild cadence_due.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cadence {
    Daily,
    Weekly,
    Monthly,
}

impl Cadence {
    pub fn interval_days(self) -> u32 {
        match self {
            Cadence::Daily => 1,
            Cadence::Weekly => 7,
            Cadence::Monthly => 30,
        }
    }
}

pub fn cadence_due(cadence: Cadence, last_run_day: u32, today: u32) -> bool {
    today.saturating_sub(last_run_day) >= cadence.interval_days()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_rules() {
        assert!(cadence_due(Cadence::Daily, 10, 11));
        assert!(!cadence_due(Cadence::Weekly, 10, 16));
        assert!(cadence_due(Cadence::Weekly, 10, 17));
        assert!(cadence_due(Cadence::Monthly, 1, 31));
    }
}

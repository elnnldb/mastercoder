//! Lab 12-02 — FP / accept-risk expiry
//!
//! **WHY:** Accepted risk and FPs must expire and re-enter triage.
//! **WORKED EXAMPLE:** expiry_day + is_expired against "today" day number.
//! **HARD MODE:** Wipe; rebuild expiry helpers.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use crate::lab_12_01_fp_decision::{Disposition, FpDecision};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FpRecord {
    pub decision: FpDecision,
    pub created_day: u32,
    pub ttl_days: u32,
}

pub fn expiry_day(rec: &FpRecord) -> u32 {
    rec.created_day.saturating_add(rec.ttl_days)
}

pub fn is_expired(rec: &FpRecord, today: u32) -> bool {
    match rec.decision.disposition {
        Disposition::FalsePositive | Disposition::AcceptRisk => today >= expiry_day(rec),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_12_01_fp_decision::{Disposition, FpDecision};

    #[test]
    fn expires() {
        let rec = FpRecord {
            decision: FpDecision {
                finding_id: "F-1".into(),
                disposition: Disposition::AcceptRisk,
                ticket_id: Some("T-1".into()),
                reason: "compensating control".into(),
            },
            created_day: 100,
            ttl_days: 30,
        };
        assert_eq!(expiry_day(&rec), 130);
        assert!(!is_expired(&rec, 129));
        assert!(is_expired(&rec, 130));
    }
}

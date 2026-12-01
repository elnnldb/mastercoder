//! Lab 12-01 — False-positive / accept-risk decision
//!
//! **WHY:** Not every finding is remediable as-is — FP and accept-risk need tickets.
//! **WORKED EXAMPLE:** FpDecision enum + requires_ticket gate.
//! **HARD MODE:** Wipe; rebuild FpDecision.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disposition {
    Open,
    FalsePositive,
    AcceptRisk,
    Remediate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FpDecision {
    pub finding_id: String,
    pub disposition: Disposition,
    pub ticket_id: Option<String>,
    pub reason: String,
}

pub fn requires_ticket(d: Disposition) -> bool {
    matches!(d, Disposition::FalsePositive | Disposition::AcceptRisk)
}

pub fn decision_valid(d: &FpDecision) -> bool {
    if d.finding_id.is_empty() || d.reason.is_empty() {
        return false;
    }
    if requires_ticket(d.disposition) {
        d.ticket_id.as_ref().map(|t| !t.is_empty()).unwrap_or(false)
    } else {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fp_needs_ticket() {
        let bad = FpDecision {
            finding_id: "F-1".into(),
            disposition: Disposition::FalsePositive,
            ticket_id: None,
            reason: "scanner noise".into(),
        };
        assert!(!decision_valid(&bad));
        let good = FpDecision {
            ticket_id: Some("TKT-9".into()),
            ..bad
        };
        assert!(decision_valid(&good));
    }
}

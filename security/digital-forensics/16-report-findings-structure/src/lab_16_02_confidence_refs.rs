//! Lab 16-02 — Confidence + evidence refs gate
//!
//! **WHY:** Confidence without evidence refs is not report-ready.
//! **HARD MODE:** Gate publish on confidence + non-empty refs.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

use super::lab_16_01_finding_struct::{validate_finding, Finding};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confidence {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankedFinding {
    pub finding: Finding,
    pub confidence: Confidence,
}

pub fn publish_ready(r: &RankedFinding) -> bool {
    validate_finding(&r.finding)
        && !r.finding.evidence_refs.is_empty()
        && matches!(r.confidence, Confidence::Medium | Confidence::High)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> RankedFinding {
        RankedFinding {
            finding: Finding {
                id: "DF-002".into(),
                title: "t".into(),
                evidence_refs: vec!["EV-1".into()],
                summary: "s".into(),
            },
            confidence: Confidence::High,
        }
    }

    #[test]
    fn gate() {
        assert!(publish_ready(&base()));
        let mut low = base();
        low.confidence = Confidence::Low;
        assert!(!publish_ready(&low));
    }
}

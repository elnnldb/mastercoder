//! Lab 17-01 — Periodic access review
//!
//! **WHY:** Entitlements rot; reviews must be due by cadence.
//! **WORKED EXAMPLE:** Review due when now >= last_review + cadence.
//! **HARD MODE:** Wipe; rebuild review_due.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessEntitlement {
    pub principal_id: String,
    pub role: String,
    pub last_review_epoch: u64,
}

pub fn review_due(ent: &AccessEntitlement, now: u64, cadence_secs: u64) -> bool {
    now.saturating_sub(ent.last_review_epoch) >= cadence_secs
}

pub fn mark_reviewed(ent: &mut AccessEntitlement, now: u64) {
    ent.last_review_epoch = now;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_due_and_marks() {
        let mut e = AccessEntitlement {
            principal_id: "u-1".into(),
            role: "admin".into(),
            last_review_epoch: 100,
        };
        assert!(review_due(&e, 100 + 86_400, 86_400));
        assert!(!review_due(&e, 150, 86_400));
        mark_reviewed(&mut e, 200);
        assert_eq!(e.last_review_epoch, 200);
    }
}

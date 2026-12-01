//! Lab 17-02 — Orphan principal gate
//!
//! **WHY:** Principals without an owner or with stale last-seen are orphans — deny/review.
//! **WORKED EXAMPLE:** Orphan if owner empty OR last_seen older than max_age.
//! **HARD MODE:** Wipe; rebuild orphan_gate.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrincipalRecord {
    pub id: String,
    pub owner: String,
    pub last_seen_epoch: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrphanDecision {
    Ok,
    Orphan,
}

pub fn orphan_gate(p: &PrincipalRecord, now: u64, max_age: u64) -> OrphanDecision {
    if p.owner.trim().is_empty() {
        return OrphanDecision::Orphan;
    }
    if now.saturating_sub(p.last_seen_epoch) > max_age {
        return OrphanDecision::Orphan;
    }
    OrphanDecision::Ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_orphans() {
        let ok = PrincipalRecord {
            id: "svc-1".into(),
            owner: "team-a".into(),
            last_seen_epoch: 900,
        };
        assert_eq!(orphan_gate(&ok, 1000, 200), OrphanDecision::Ok);
        let no_owner = PrincipalRecord {
            id: "svc-2".into(),
            owner: " ".into(),
            last_seen_epoch: 900,
        };
        assert_eq!(orphan_gate(&no_owner, 1000, 200), OrphanDecision::Orphan);
        let stale = PrincipalRecord {
            id: "svc-3".into(),
            owner: "team-a".into(),
            last_seen_epoch: 100,
        };
        assert_eq!(orphan_gate(&stale, 1000, 200), OrphanDecision::Orphan);
    }
}

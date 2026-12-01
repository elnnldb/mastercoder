//! Lab 10-01 — reorg depth policy and tip switch
//!
//! **WHY:** Clients and exchanges treat deep reorgs as catastrophic. Policy
//! caps how many blocks can be rolled back; deeper forks are rejected.
//! **WORKED EXAMPLE:** tip height 100, max_reorg 6; competing tip that
//! diverges at 90 (depth 10) → RejectTooDeep; diverge at 97 → TipSwitched.
//! **HARD MODE:** Wipe; rebuild `ReorgPolicy::evaluate`.
//! DEFENSIVE LAB — no P2P; fork choice sketch only.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReorgErr {
    ZeroMaxDepth,
    EmptyHash,
    SameTip,
    RejectTooDeep { depth: u64, max: u64 },
    LowerOrEqualWork,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainTip {
    pub hash: String,
    pub height: u64,
    pub cumulative_work: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReorgPolicy {
    pub max_reorg_depth: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReorgDecision {
    KeepCurrent,
    TipSwitch {
        from: String,
        to: String,
        depth: u64,
    },
}

impl ReorgPolicy {
    pub fn new(max_reorg_depth: u64) -> Result<Self, ReorgErr> {
        if max_reorg_depth == 0 {
            return Err(ReorgErr::ZeroMaxDepth);
        }
        Ok(Self { max_reorg_depth })
    }

    /// `fork_height` = last common ancestor height.
    pub fn reorg_depth(current_height: u64, fork_height: u64) -> u64 {
        current_height.saturating_sub(fork_height)
    }

    pub fn evaluate(
        &self,
        current: &ChainTip,
        candidate: &ChainTip,
        fork_height: u64,
    ) -> Result<ReorgDecision, ReorgErr> {
        if current.hash.trim().is_empty() || candidate.hash.trim().is_empty() {
            return Err(ReorgErr::EmptyHash);
        }
        if current.hash == candidate.hash {
            return Err(ReorgErr::SameTip);
        }
        let depth = Self::reorg_depth(current.height, fork_height);
        if depth > self.max_reorg_depth {
            return Err(ReorgErr::RejectTooDeep {
                depth,
                max: self.max_reorg_depth,
            });
        }
        if candidate.cumulative_work <= current.cumulative_work {
            return Err(ReorgErr::LowerOrEqualWork);
        }
        if depth == 0 {
            return Ok(ReorgDecision::KeepCurrent);
        }
        Ok(ReorgDecision::TipSwitch {
            from: current.hash.clone(),
            to: candidate.hash.clone(),
            depth,
        })
    }
}

/// Legacy façade: confirmations met when depth >= need and need > 0.
pub fn confirmed(depth: u64, need: u64) -> bool {
    need > 0 && depth >= need
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tip(hash: &str, height: u64, work: u64) -> ChainTip {
        ChainTip {
            hash: hash.into(),
            height,
            cumulative_work: work,
        }
    }

    #[test]
    fn rejects_deep_reorg_allows_shallow() {
        let p = ReorgPolicy::new(6).unwrap();
        let cur = tip("A", 100, 1000);
        let deep = tip("B", 101, 1100);
        assert_eq!(
            p.evaluate(&cur, &deep, 90),
            Err(ReorgErr::RejectTooDeep { depth: 10, max: 6 })
        );
        let shallow = tip("C", 101, 1100);
        match p.evaluate(&cur, &shallow, 97).unwrap() {
            ReorgDecision::TipSwitch { from, to, depth } => {
                assert_eq!(from, "A");
                assert_eq!(to, "C");
                assert_eq!(depth, 3);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn work_and_same_tip_and_confirmed() {
        let p = ReorgPolicy::new(6).unwrap();
        let cur = tip("A", 50, 500);
        let weak = tip("B", 51, 400);
        assert_eq!(
            p.evaluate(&cur, &weak, 49),
            Err(ReorgErr::LowerOrEqualWork)
        );
        assert_eq!(p.evaluate(&cur, &cur, 49), Err(ReorgErr::SameTip));
        assert!(confirmed(6, 6));
        assert!(!confirmed(2, 6));
        assert!(!confirmed(6, 0));
        assert_eq!(ReorgPolicy::new(0), Err(ReorgErr::ZeroMaxDepth));
    }
}

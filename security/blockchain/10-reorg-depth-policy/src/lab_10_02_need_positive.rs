//! Lab 10-02 — confirmation requirement must be positive
//!
//! **WHY:** A zero confirmation threshold makes every tip "final" and disables
//! reorg protection. Policy construction must fail closed.
//! **WORKED EXAMPLE:** need=0 → InvalidNeed; need=6 with depth=6 → Final;
//! depth=5 → Pending.
//! **HARD MODE:** Wipe; rebuild `FinalityGate`.
//! DEFENSIVE LAB — exchange-style confirmation gate sketch.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinalityErr {
    InvalidNeed,
    NegativeDepth,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finality {
    Pending { have: u64, need: u64 },
    Final { confirmations: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinalityGate {
    need: u64,
}

impl FinalityGate {
    pub fn new(need: u64) -> Result<Self, FinalityErr> {
        if need == 0 {
            return Err(FinalityErr::InvalidNeed);
        }
        Ok(Self { need })
    }

    pub fn need(&self) -> u64 {
        self.need
    }

    pub fn check(&self, confirmations: u64) -> Finality {
        if confirmations >= self.need {
            Finality::Final {
                confirmations,
            }
        } else {
            Finality::Pending {
                have: confirmations,
                need: self.need,
            }
        }
    }

    /// Remaining confirmations until finality (0 if already final).
    pub fn remaining(&self, confirmations: u64) -> u64 {
        self.need.saturating_sub(confirmations)
    }

    /// Whether a reorg of `depth` would violate assumed finality.
    pub fn reorg_breaks_finality(&self, confirmations: u64, reorg_depth: u64) -> bool {
        matches!(self.check(confirmations), Finality::Final { .. }) && reorg_depth > 0
            && reorg_depth > confirmations.saturating_sub(self.need.saturating_sub(1))
    }
}

/// Legacy façade.
pub fn need_ok(n: u64) -> bool {
    n > 0
}

pub fn validate_need(n: u64) -> Result<u64, FinalityErr> {
    if n == 0 {
        Err(FinalityErr::InvalidNeed)
    } else {
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs_and_rejects_zero() {
        assert_eq!(FinalityGate::new(0), Err(FinalityErr::InvalidNeed));
        assert!(!need_ok(0));
        assert!(need_ok(1));
        let g = FinalityGate::new(6).unwrap();
        assert_eq!(g.need(), 6);
        assert_eq!(validate_need(3).unwrap(), 3);
    }

    #[test]
    fn pending_vs_final_matrix() {
        let g = FinalityGate::new(6).unwrap();
        assert_eq!(
            g.check(5),
            Finality::Pending { have: 5, need: 6 }
        );
        assert_eq!(
            g.check(6),
            Finality::Final { confirmations: 6 }
        );
        assert_eq!(g.remaining(4), 2);
        assert_eq!(g.remaining(10), 0);
    }

    #[test]
    fn reorg_against_assumed_finality() {
        let g = FinalityGate::new(3).unwrap();
        // Not yet final → reorg does not "break finality" flag
        assert!(!g.reorg_breaks_finality(1, 1));
        // Final with 3 confs; any positive reorg that reaches into assumed window
        assert!(g.reorg_breaks_finality(3, 2));
        assert!(!g.reorg_breaks_finality(3, 0));
    }
}

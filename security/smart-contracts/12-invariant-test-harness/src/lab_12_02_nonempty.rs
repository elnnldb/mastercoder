//! Lab 12-02 — Nonempty holders + post-mutation invariant
//!
//! **WHY:** Fuzz campaigns track holder count; empty ledgers with nonzero supply
//! are a red flag. After each mutation, re-check conservation.
//! **WORKED EXAMPLE:** mint creates holder; burn-to-zero drops holder count.
//! **HARD MODE:** Wipe; rebuild HolderSet + mutation loop checker.

use crate::lab_12_01_invariant::{InvErr, InvariantHarness};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HolderErr {
    Inv(InvErr),
    NoHolders,
    IndexOob,
}

#[derive(Debug, Clone)]
pub struct HolderSet {
    harness: InvariantHarness,
}

impl HolderSet {
    pub fn from_balances(balances: Vec<u64>, total: u64) -> Result<Self, HolderErr> {
        let h = InvariantHarness::new(balances, total);
        h.check().map_err(HolderErr::Inv)?;
        Ok(Self { harness: h })
    }

    pub fn holder_count(&self) -> usize {
        self.harness.balances.iter().filter(|&&b| b > 0).count()
    }

    pub fn require_holders(&self) -> Result<usize, HolderErr> {
        let n = self.holder_count();
        if n == 0 {
            return Err(HolderErr::NoHolders);
        }
        Ok(n)
    }

    pub fn mutate_transfer(&mut self, from: usize, to: usize, amount: u64) -> Result<(), HolderErr> {
        self.harness
            .transfer(from, to, amount)
            .map_err(HolderErr::Inv)
    }

    pub fn mint_to(&mut self, idx: usize, amount: u64) -> Result<(), HolderErr> {
        if idx >= self.harness.balances.len() {
            return Err(HolderErr::IndexOob);
        }
        self.harness.balances[idx] = self.harness.balances[idx]
            .checked_add(amount)
            .ok_or(HolderErr::Inv(InvErr::Overflow))?;
        self.harness.total_supply = self
            .harness
            .total_supply
            .checked_add(amount)
            .ok_or(HolderErr::Inv(InvErr::Overflow))?;
        self.harness.check().map_err(HolderErr::Inv)
    }
}

pub fn has_holders(n: usize) -> bool {
    n > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holders_and_mutations() {
        let mut s = HolderSet::from_balances(vec![5, 0], 5).unwrap();
        assert_eq!(s.require_holders().unwrap(), 1);
        assert!(has_holders(1));
        s.mutate_transfer(0, 1, 2).unwrap();
        assert_eq!(s.holder_count(), 2);
        s.mint_to(1, 3).unwrap();
        assert_eq!(s.harness.total_supply, 8);
    }

    #[test]
    fn rejects_empty_and_broken() {
        assert!(!has_holders(0));
        let s = HolderSet::from_balances(vec![0, 0], 0).unwrap();
        assert!(matches!(s.require_holders(), Err(HolderErr::NoHolders)));
        assert!(matches!(
            HolderSet::from_balances(vec![1], 2),
            Err(HolderErr::Inv(_))
        ));
    }
}

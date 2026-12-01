//! Lab 07-02 — totalSupply conservation across transfers
//!
//! **WHY:** ERC-20 invariant: sum(balances) == totalSupply (except explicit
//! mint/burn). Transfers must conserve the tracked total.
//! **WORKED EXAMPLE:** mint 10, transfer 4 → total still 10; burn drops total.
//! **HARD MODE:** Wipe; rebuild SupplyTracker + conserved check.

use crate::lab_07_01_transfer::{Address, TokenLedger, TransferErr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupplyErr {
    Transfer(TransferErr),
    BrokenInvariant { sum: u64, total: u64 },
    Underflow,
}

#[derive(Debug, Clone)]
pub struct SupplyTracker {
    pub ledger: TokenLedger,
    pub total_supply: u64,
}

impl SupplyTracker {
    pub fn new() -> Self {
        Self {
            ledger: TokenLedger::new(),
            total_supply: 0,
        }
    }

    pub fn mint(&mut self, to: Address, amount: u64) -> Result<(), SupplyErr> {
        self.ledger
            .mint(to, amount)
            .map_err(SupplyErr::Transfer)?;
        self.total_supply = self
            .total_supply
            .checked_add(amount)
            .ok_or(SupplyErr::Underflow)?;
        self.check_invariant()
    }

    pub fn transfer(&mut self, from: Address, to: Address, amount: u64) -> Result<(), SupplyErr> {
        self.ledger
            .transfer(from, to, amount)
            .map_err(SupplyErr::Transfer)?;
        self.check_invariant()
    }

    pub fn burn(&mut self, from: Address, amount: u64) -> Result<(), SupplyErr> {
        // temporary allow zero recipient as burn sink
        self.ledger.reject_zero_recipient = false;
        let r = self.ledger.transfer(from, Address::ZERO, amount);
        self.ledger.reject_zero_recipient = true;
        r.map_err(SupplyErr::Transfer)?;
        self.total_supply = self
            .total_supply
            .checked_sub(amount)
            .ok_or(SupplyErr::Underflow)?;
        self.check_invariant()
    }

    pub fn check_invariant(&self) -> Result<(), SupplyErr> {
        let sum = self.ledger.total_tracked();
        if sum != self.total_supply {
            return Err(SupplyErr::BrokenInvariant {
                sum,
                total: self.total_supply,
            });
        }
        Ok(())
    }
}

impl Default for SupplyTracker {
    fn default() -> Self {
        Self::new()
    }
}

pub fn conserved(before: u64, after: u64) -> bool {
    before == after
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_conserves_supply() {
        let mut s = SupplyTracker::new();
        let a = Address::from_byte(1);
        let b = Address::from_byte(2);
        s.mint(a, 10).unwrap();
        let before = s.total_supply;
        s.transfer(a, b, 4).unwrap();
        assert!(conserved(before, s.total_supply));
        assert_eq!(s.ledger.balance_of(a) + s.ledger.balance_of(b), 10);
    }

    #[test]
    fn burn_reduces_and_broken_detected() {
        let mut s = SupplyTracker::new();
        let a = Address::from_byte(1);
        s.mint(a, 5).unwrap();
        s.burn(a, 2).unwrap();
        assert_eq!(s.total_supply, 3);
        // manually break
        s.total_supply = 99;
        assert!(matches!(
            s.check_invariant(),
            Err(SupplyErr::BrokenInvariant { .. })
        ));
        assert!(!conserved(10, 9));
    }
}

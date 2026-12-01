//! ERC-20 invariant harness — totalSupply == sum(balances)
//!
//! **WHY:** Project-level helper used by fuzz/property tests across the track.
//! Conserved transfers, mint/burn, and broken-invariant detection.
//! **WORKED EXAMPLE:** balances [2,3] total 5 → ok; transfer conserves; mismatch errs.
//! **NOTE:** EVM host façade only — no real chain.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HarnessErr {
    BrokenInvariant { sum: u64, total: u64 },
    InsufficientBalance { index: usize, have: u64, need: u64 },
    IndexOob { index: usize, len: usize },
    Overflow,
    ZeroTotalWithHolders,
}

#[derive(Debug, Clone)]
pub struct Erc20InvariantHarness {
    balances: Vec<u64>,
    total_supply: u64,
}

impl Erc20InvariantHarness {
    pub fn new(balances: Vec<u64>, total_supply: u64) -> Result<Self, HarnessErr> {
        let h = Self {
            balances,
            total_supply,
        };
        h.assert_conserved()?;
        Ok(h)
    }

    pub fn sum_balances(&self) -> Result<u64, HarnessErr> {
        let mut s = 0u64;
        for b in &self.balances {
            s = s.checked_add(*b).ok_or(HarnessErr::Overflow)?;
        }
        Ok(s)
    }

    pub fn assert_conserved(&self) -> Result<(), HarnessErr> {
        let sum = self.sum_balances()?;
        if sum != self.total_supply {
            return Err(HarnessErr::BrokenInvariant {
                sum,
                total: self.total_supply,
            });
        }
        if self.total_supply == 0 && self.balances.iter().any(|&b| b > 0) {
            return Err(HarnessErr::ZeroTotalWithHolders);
        }
        Ok(())
    }

    pub fn transfer(&mut self, from: usize, to: usize, amount: u64) -> Result<(), HarnessErr> {
        let len = self.balances.len();
        if from >= len {
            return Err(HarnessErr::IndexOob { index: from, len });
        }
        if to >= len {
            return Err(HarnessErr::IndexOob { index: to, len });
        }
        let have = self.balances[from];
        if have < amount {
            return Err(HarnessErr::InsufficientBalance {
                index: from,
                have,
                need: amount,
            });
        }
        self.balances[from] = have - amount;
        self.balances[to] = self.balances[to]
            .checked_add(amount)
            .ok_or(HarnessErr::Overflow)?;
        self.assert_conserved()
    }

    pub fn mint(&mut self, to: usize, amount: u64) -> Result<(), HarnessErr> {
        if to >= self.balances.len() {
            return Err(HarnessErr::IndexOob {
                index: to,
                len: self.balances.len(),
            });
        }
        self.balances[to] = self.balances[to]
            .checked_add(amount)
            .ok_or(HarnessErr::Overflow)?;
        self.total_supply = self
            .total_supply
            .checked_add(amount)
            .ok_or(HarnessErr::Overflow)?;
        self.assert_conserved()
    }

    pub fn burn(&mut self, from: usize, amount: u64) -> Result<(), HarnessErr> {
        if from >= self.balances.len() {
            return Err(HarnessErr::IndexOob {
                index: from,
                len: self.balances.len(),
            });
        }
        let have = self.balances[from];
        if have < amount {
            return Err(HarnessErr::InsufficientBalance {
                index: from,
                have,
                need: amount,
            });
        }
        self.balances[from] = have - amount;
        self.total_supply = self
            .total_supply
            .checked_sub(amount)
            .ok_or(HarnessErr::Overflow)?;
        self.assert_conserved()
    }

    pub fn total_supply(&self) -> u64 {
        self.total_supply
    }

    pub fn balances(&self) -> &[u64] {
        &self.balances
    }
}

/// Compatibility: true when sum(balances) == total.
pub fn conserved(balances: &[u64], total: u64) -> bool {
    balances.iter().copied().sum::<u64>() == total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conserved_transfer_mint_burn() {
        assert!(conserved(&[2, 3], 5));
        let mut h = Erc20InvariantHarness::new(vec![2, 3], 5).unwrap();
        h.transfer(0, 1, 1).unwrap();
        assert_eq!(h.balances(), &[1, 4]);
        assert_eq!(h.total_supply(), 5);
        h.mint(0, 2).unwrap();
        assert_eq!(h.total_supply(), 7);
        h.burn(1, 1).unwrap();
        assert_eq!(h.total_supply(), 6);
        assert!(h.assert_conserved().is_ok());
    }

    #[test]
    fn rejects_broken_and_overdraw() {
        assert!(!conserved(&[2, 2], 5));
        assert!(matches!(
            Erc20InvariantHarness::new(vec![2, 2], 5),
            Err(HarnessErr::BrokenInvariant { .. })
        ));
        let mut h = Erc20InvariantHarness::new(vec![2, 3], 5).unwrap();
        assert!(matches!(
            h.transfer(0, 1, 9),
            Err(HarnessErr::InsufficientBalance { .. })
        ));
        assert!(matches!(
            h.transfer(9, 0, 1),
            Err(HarnessErr::IndexOob { .. })
        ));
    }
}

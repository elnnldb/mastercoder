//! Lab 12-01 — totalSupply == sum(balances) invariant helpers
//!
//! **WHY:** Invariant tests fuzz sequences of mint/burn/transfer and assert
//! conservation. Helpers compute sum and diff for Foundry-style façades.
//! **WORKED EXAMPLE:** balances [1,2,3], total 6 → hold; total 5 → break.
//! **HARD MODE:** Wipe; rebuild InvariantHarness with assert/diff APIs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvErr {
    Broken { sum: u64, total: u64 },
    EmptyBalances,
    Overflow,
}

#[derive(Debug, Clone)]
pub struct InvariantHarness {
    pub balances: Vec<u64>,
    pub total_supply: u64,
}

impl InvariantHarness {
    pub fn new(balances: Vec<u64>, total_supply: u64) -> Self {
        Self {
            balances,
            total_supply,
        }
    }

    pub fn sum_balances(&self) -> Result<u64, InvErr> {
        let mut s = 0u64;
        for b in &self.balances {
            s = s.checked_add(*b).ok_or(InvErr::Overflow)?;
        }
        Ok(s)
    }

    pub fn check(&self) -> Result<(), InvErr> {
        let sum = self.sum_balances()?;
        if sum != self.total_supply {
            return Err(InvErr::Broken {
                sum,
                total: self.total_supply,
            });
        }
        Ok(())
    }

    pub fn transfer(&mut self, from: usize, to: usize, amount: u64) -> Result<(), InvErr> {
        if from >= self.balances.len() || to >= self.balances.len() {
            return Err(InvErr::EmptyBalances);
        }
        if self.balances[from] < amount {
            return Err(InvErr::Broken {
                sum: self.sum_balances()?,
                total: self.total_supply,
            });
        }
        self.balances[from] -= amount;
        self.balances[to] = self.balances[to]
            .checked_add(amount)
            .ok_or(InvErr::Overflow)?;
        self.check()
    }

    pub fn diff(&self) -> Result<i128, InvErr> {
        let sum = self.sum_balances()? as i128;
        Ok(sum - self.total_supply as i128)
    }
}

pub fn supply_invariant(balances: &[u64], total: u64) -> bool {
    balances.iter().copied().sum::<u64>() == total
}

pub fn assert_supply(balances: &[u64], total: u64) -> Result<(), InvErr> {
    let h = InvariantHarness::new(balances.to_vec(), total);
    h.check()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_and_transfers() {
        assert!(supply_invariant(&[1, 2, 3], 6));
        let mut h = InvariantHarness::new(vec![10, 0], 10);
        h.check().unwrap();
        h.transfer(0, 1, 4).unwrap();
        assert_eq!(h.balances, vec![6, 4]);
        assert_eq!(h.diff().unwrap(), 0);
        assert!(assert_supply(&[6, 4], 10).is_ok());
    }

    #[test]
    fn detects_break() {
        assert!(!supply_invariant(&[1, 2], 6));
        assert!(matches!(
            assert_supply(&[1, 2], 6),
            Err(InvErr::Broken { sum: 3, total: 6 })
        ));
        let h = InvariantHarness::new(vec![1, 1], 5);
        assert_eq!(h.diff().unwrap(), -3);
    }
}

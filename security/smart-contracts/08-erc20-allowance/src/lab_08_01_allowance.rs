//! Lab 08-01 — ERC-20 allowance + transferFrom
//!
//! **WHY:** Spenders move tokens within an approved allowance. transferFrom must
//! debit balance *and* allowance, rejecting either shortfall.
//! **WORKED EXAMPLE:** bal=10, allow=5 → transferFrom 3 → bal=7, allow=2.
//! **HARD MODE:** Wipe; rebuild AllowanceBook with transfer_from Result API.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Addr(pub u8);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AllowErr {
    InsufficientAllowance { have: u64, need: u64 },
    InsufficientBalance { have: u64, need: u64 },
    ZeroAddress,
    Overflow,
}

#[derive(Debug, Default, Clone)]
pub struct AllowanceBook {
    balances: Vec<(Addr, u64)>,
    /// (owner, spender) → amount
    allowances: Vec<(Addr, Addr, u64)>,
}

impl AllowanceBook {
    pub fn new() -> Self {
        Self::default()
    }

    fn bal_mut(&mut self, a: Addr) -> &mut u64 {
        if let Some(i) = self.balances.iter().position(|(x, _)| *x == a) {
            return &mut self.balances[i].1;
        }
        self.balances.push((a, 0));
        let i = self.balances.len() - 1;
        &mut self.balances[i].1
    }

    pub fn balance(&self, a: Addr) -> u64 {
        self.balances
            .iter()
            .find(|(x, _)| *x == a)
            .map(|(_, b)| *b)
            .unwrap_or(0)
    }

    pub fn allowance(&self, owner: Addr, spender: Addr) -> u64 {
        self.allowances
            .iter()
            .find(|(o, s, _)| *o == owner && *s == spender)
            .map(|(_, _, v)| *v)
            .unwrap_or(0)
    }

    fn allowance_mut(&mut self, owner: Addr, spender: Addr) -> &mut u64 {
        if let Some(i) = self
            .allowances
            .iter()
            .position(|(o, s, _)| *o == owner && *s == spender)
        {
            return &mut self.allowances[i].2;
        }
        self.allowances.push((owner, spender, 0));
        let i = self.allowances.len() - 1;
        &mut self.allowances[i].2
    }

    pub fn set_balance(&mut self, a: Addr, v: u64) {
        *self.bal_mut(a) = v;
    }

    pub fn set_allowance(&mut self, owner: Addr, spender: Addr, v: u64) {
        *self.allowance_mut(owner, spender) = v;
    }

    pub fn transfer_from(
        &mut self,
        owner: Addr,
        spender: Addr,
        to: Addr,
        amount: u64,
    ) -> Result<(), AllowErr> {
        if owner.0 == 0 || spender.0 == 0 || to.0 == 0 {
            return Err(AllowErr::ZeroAddress);
        }
        let allow = self.allowance(owner, spender);
        if allow < amount {
            return Err(AllowErr::InsufficientAllowance {
                have: allow,
                need: amount,
            });
        }
        let bal = self.balance(owner);
        if bal < amount {
            return Err(AllowErr::InsufficientBalance {
                have: bal,
                need: amount,
            });
        }
        *self.allowance_mut(owner, spender) = allow - amount;
        *self.bal_mut(owner) = bal - amount;
        let tb = self.balance(to);
        *self.bal_mut(to) = tb.checked_add(amount).ok_or(AllowErr::Overflow)?;
        Ok(())
    }
}

/// Compatibility raw-pointer style API.
pub fn transfer_from(
    bal_from: &mut u64,
    bal_to: &mut u64,
    allowance: &mut u64,
    amount: u64,
) -> bool {
    if *allowance < amount || *bal_from < amount {
        return false;
    }
    *allowance -= amount;
    *bal_from -= amount;
    *bal_to = *bal_to + amount;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_from_updates() {
        let (mut a, mut b, mut al) = (10u64, 0u64, 5u64);
        assert!(transfer_from(&mut a, &mut b, &mut al, 3));
        assert_eq!((a, b, al), (7, 3, 2));
        let mut book = AllowanceBook::new();
        book.set_balance(Addr(1), 10);
        book.set_allowance(Addr(1), Addr(2), 5);
        book.transfer_from(Addr(1), Addr(2), Addr(3), 3).unwrap();
        assert_eq!(book.balance(Addr(1)), 7);
        assert_eq!(book.balance(Addr(3)), 3);
        assert_eq!(book.allowance(Addr(1), Addr(2)), 2);
    }

    #[test]
    fn rejects_short_allowance_and_balance() {
        let mut book = AllowanceBook::new();
        book.set_balance(Addr(1), 10);
        book.set_allowance(Addr(1), Addr(2), 1);
        assert!(matches!(
            book.transfer_from(Addr(1), Addr(2), Addr(3), 5),
            Err(AllowErr::InsufficientAllowance { .. })
        ));
        book.set_allowance(Addr(1), Addr(2), 100);
        book.set_balance(Addr(1), 2);
        assert!(matches!(
            book.transfer_from(Addr(1), Addr(2), Addr(3), 5),
            Err(AllowErr::InsufficientBalance { .. })
        ));
        let (mut a, mut b, mut al) = (1u64, 0u64, 5u64);
        assert!(!transfer_from(&mut a, &mut b, &mut al, 3));
    }
}

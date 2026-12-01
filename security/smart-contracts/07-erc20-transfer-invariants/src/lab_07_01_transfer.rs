//! Lab 07-01 — ERC-20 transfer balances (overdraw + zero-address policy)
//!
//! **WHY:** Transfers must debit sender and credit recipient atomically, reject
//! overdraws, and apply a zero-address policy (burn vs reject).
//! **WORKED EXAMPLE:** bal[0]=10 → transfer 4 to 1 → [6,4]; overdraw fails.
//! **HARD MODE:** Wipe; rebuild TokenLedger with Address + TransferErr.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Address(pub [u8; 20]);

impl Address {
    pub const ZERO: Address = Address([0u8; 20]);

    pub fn from_byte(b: u8) -> Self {
        let mut a = [0u8; 20];
        a[19] = b;
        Address(a)
    }

    pub fn is_zero(&self) -> bool {
        self.0.iter().all(|&x| x == 0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferErr {
    InsufficientBalance { have: u64, need: u64 },
    ZeroAddressSender,
    ZeroAddressRecipient,
    SelfTransfer,
    Overflow,
}

#[derive(Debug, Clone, Default)]
pub struct TokenLedger {
    balances: Vec<(Address, u64)>,
    pub reject_zero_recipient: bool,
}

impl TokenLedger {
    pub fn new() -> Self {
        Self {
            balances: Vec::new(),
            reject_zero_recipient: true,
        }
    }

    fn bal_idx(&self, a: Address) -> Option<usize> {
        self.balances.iter().position(|(x, _)| *x == a)
    }

    pub fn balance_of(&self, a: Address) -> u64 {
        self.bal_idx(a)
            .map(|i| self.balances[i].1)
            .unwrap_or(0)
    }

    pub fn mint(&mut self, to: Address, amount: u64) -> Result<(), TransferErr> {
        if to.is_zero() {
            return Err(TransferErr::ZeroAddressRecipient);
        }
        let i = match self.bal_idx(to) {
            Some(i) => i,
            None => {
                self.balances.push((to, 0));
                self.balances.len() - 1
            }
        };
        self.balances[i].1 = self.balances[i]
            .1
            .checked_add(amount)
            .ok_or(TransferErr::Overflow)?;
        Ok(())
    }

    pub fn transfer(&mut self, from: Address, to: Address, amount: u64) -> Result<(), TransferErr> {
        if from.is_zero() {
            return Err(TransferErr::ZeroAddressSender);
        }
        if to.is_zero() && self.reject_zero_recipient {
            return Err(TransferErr::ZeroAddressRecipient);
        }
        if from == to {
            return Err(TransferErr::SelfTransfer);
        }
        let have = self.balance_of(from);
        if have < amount {
            return Err(TransferErr::InsufficientBalance { have, need: amount });
        }
        // debit
        let fi = self.bal_idx(from).unwrap();
        self.balances[fi].1 = have - amount;
        if to.is_zero() {
            // burn path when policy allows
            return Ok(());
        }
        let ti = match self.bal_idx(to) {
            Some(i) => i,
            None => {
                self.balances.push((to, 0));
                self.balances.len() - 1
            }
        };
        self.balances[ti].1 = self.balances[ti]
            .1
            .checked_add(amount)
            .ok_or(TransferErr::Overflow)?;
        Ok(())
    }

    pub fn total_tracked(&self) -> u64 {
        self.balances.iter().map(|(_, b)| *b).sum()
    }
}

/// Index-based compatibility API over a slice of balances.
pub fn transfer(balances: &mut [u64], from: usize, to: usize, amount: u64) -> bool {
    if from >= balances.len() || to >= balances.len() || from == to {
        return false;
    }
    if balances[from] < amount {
        return false;
    }
    balances[from] -= amount;
    balances[to] = balances[to].saturating_add(amount);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_updates_balances() {
        let mut b = [10u64, 0];
        assert!(transfer(&mut b, 0, 1, 4));
        assert_eq!(b, [6, 4]);
        let mut led = TokenLedger::new();
        let a = Address::from_byte(1);
        let c = Address::from_byte(2);
        led.mint(a, 10).unwrap();
        led.transfer(a, c, 4).unwrap();
        assert_eq!(led.balance_of(a), 6);
        assert_eq!(led.balance_of(c), 4);
    }

    #[test]
    fn rejects_overdraw_and_zero() {
        let mut b = [1u64, 0];
        assert!(!transfer(&mut b, 0, 1, 5));
        let mut led = TokenLedger::new();
        let a = Address::from_byte(1);
        led.mint(a, 3).unwrap();
        assert!(matches!(
            led.transfer(a, Address::from_byte(2), 9),
            Err(TransferErr::InsufficientBalance { .. })
        ));
        assert!(matches!(
            led.transfer(a, Address::ZERO, 1),
            Err(TransferErr::ZeroAddressRecipient)
        ));
    }
}

//! Lab 06-02 — next nonce; reject gaps
//!
//! **WHY:** A gap (tx.nonce > account.nonce) leaves un-fillable holes and breaks
//! ordered apply. Only `expected` or future-queue policies apply; this lab
//! rejects gaps outright (strict sequential).
//! **WORKED EXAMPLE:** expected=5, tx=5 → Ok(next=6); tx=7 → Gap.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextErr {
    Gap { expected: u64, got: u64 },
    Replay { expected: u64, got: u64 },
    Overflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountNonce {
    pub value: u64,
}

impl AccountNonce {
    pub fn new(value: u64) -> Self {
        Self { value }
    }

    pub fn expected(&self) -> u64 {
        self.value
    }

    pub fn next_after_success(&self) -> Result<u64, NextErr> {
        self.value.checked_add(1).ok_or(NextErr::Overflow)
    }

    pub fn apply_tx_nonce(&mut self, tx_nonce: u64) -> Result<u64, NextErr> {
        check_strict_next(self.value, tx_nonce)?;
        self.value = self.next_after_success()?;
        Ok(self.value)
    }
}

pub fn check_strict_next(expected: u64, tx_nonce: u64) -> Result<(), NextErr> {
    use std::cmp::Ordering;
    match tx_nonce.cmp(&expected) {
        Ordering::Equal => Ok(()),
        Ordering::Less => Err(NextErr::Replay {
            expected,
            got: tx_nonce,
        }),
        Ordering::Greater => Err(NextErr::Gap {
            expected,
            got: tx_nonce,
        }),
    }
}

pub fn preview_next(expected: u64) -> Result<u64, NextErr> {
    expected.checked_add(1).ok_or(NextErr::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequential_apply_advances() {
        let mut acct = AccountNonce::new(5);
        assert_eq!(acct.expected(), 5);
        assert_eq!(preview_next(5).unwrap(), 6);
        assert_eq!(acct.apply_tx_nonce(5).unwrap(), 6);
        assert_eq!(acct.apply_tx_nonce(6).unwrap(), 7);
    }

    #[test]
    fn gap_and_replay_fail() {
        let mut acct = AccountNonce::new(5);
        assert_eq!(
            check_strict_next(5, 7),
            Err(NextErr::Gap {
                expected: 5,
                got: 7
            })
        );
        assert_eq!(
            acct.apply_tx_nonce(7),
            Err(NextErr::Gap {
                expected: 5,
                got: 7
            })
        );
        assert_eq!(
            check_strict_next(5, 3),
            Err(NextErr::Replay {
                expected: 5,
                got: 3
            })
        );
        let maxed = AccountNonce::new(u64::MAX);
        assert_eq!(maxed.next_after_success(), Err(NextErr::Overflow));
    }
}

//! Lab 06-01 — account nonce exact match; reject replay
//!
//! **WHY:** Account-model chains require tx.nonce == account.nonce. Reusing a
//! nonce is a replay; the gate must fail closed before balance mutation.
//! **WORKED EXAMPLE:** account nonce 3, tx nonce 3 → Ok and bump to 4; tx 3 again → Replay.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NonceErr {
    UnknownAccount,
    Replay { expected: u64, got: u64 },
    EmptyAccount,
}

#[derive(Debug, Default, Clone)]
pub struct NonceBook {
    nonces: HashMap<String, u64>,
}

impl NonceBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self, account: impl Into<String>, start: u64) -> Result<(), NonceErr> {
        let a = account.into();
        if a.is_empty() {
            return Err(NonceErr::EmptyAccount);
        }
        self.nonces.entry(a).or_insert(start);
        Ok(())
    }

    pub fn current(&self, account: &str) -> Result<u64, NonceErr> {
        self.nonces
            .get(account)
            .copied()
            .ok_or(NonceErr::UnknownAccount)
    }

    /// Accept only exact match; then increment.
    pub fn consume(&mut self, account: &str, tx_nonce: u64) -> Result<u64, NonceErr> {
        let entry = self
            .nonces
            .get_mut(account)
            .ok_or(NonceErr::UnknownAccount)?;
        if *entry != tx_nonce {
            return Err(NonceErr::Replay {
                expected: *entry,
                got: tx_nonce,
            });
        }
        *entry = entry.saturating_add(1);
        Ok(*entry)
    }
}

pub fn nonce_matches(account_nonce: u64, tx_nonce: u64) -> Result<(), NonceErr> {
    if account_nonce == tx_nonce {
        Ok(())
    } else {
        Err(NonceErr::Replay {
            expected: account_nonce,
            got: tx_nonce,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_match_consumes_and_bumps() {
        let mut book = NonceBook::new();
        book.open("alice", 3).unwrap();
        assert_eq!(book.current("alice").unwrap(), 3);
        nonce_matches(3, 3).unwrap();
        assert_eq!(book.consume("alice", 3).unwrap(), 4);
        assert_eq!(book.current("alice").unwrap(), 4);
    }

    #[test]
    fn replay_and_unknown_rejected() {
        let mut book = NonceBook::new();
        book.open("bob", 1).unwrap();
        book.consume("bob", 1).unwrap();
        assert_eq!(
            book.consume("bob", 1),
            Err(NonceErr::Replay {
                expected: 2,
                got: 1
            })
        );
        assert_eq!(book.current("carol"), Err(NonceErr::UnknownAccount));
        assert_eq!(book.open("", 0), Err(NonceErr::EmptyAccount));
        assert!(nonce_matches(5, 4).is_err());
    }
}

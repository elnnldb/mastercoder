//! Lab 06-01 — unique nonce policy
//!
//! **WHY:** Under many modes, nonce reuse with the same key is catastrophic.
//! Generate random 96–128-bit nonces or use a counter carefully.
//!
//! **WORKED EXAMPLE:** NonceVault refuses duplicates for a key id.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::rand::{SecureRandom, SystemRandom};
use std::collections::HashSet;

pub struct NonceVault {
    seen: HashSet<(String, Vec<u8>)>,
}

impl NonceVault {
    pub fn new() -> Self {
        Self {
            seen: HashSet::new(),
        }
    }

    pub fn fresh(&mut self, key_id: &str, nbytes: usize) -> Result<Vec<u8>, String> {
        let rng = SystemRandom::new();
        for _ in 0..8 {
            let mut n = vec![0u8; nbytes];
            rng.fill(&mut n).map_err(|_| "CSPRNG failure")?;
            let k = (key_id.to_string(), n.clone());
            if !self.seen.contains(&k) {
                self.seen.insert(k);
                return Ok(n);
            }
        }
        Err("failed to allocate unique nonce".into())
    }

    pub fn remember(&mut self, key_id: &str, nonce: &[u8]) -> Result<(), String> {
        let k = (key_id.to_string(), nonce.to_vec());
        if self.seen.contains(&k) {
            return Err("nonce reuse detected".into());
        }
        self.seen.insert(k);
        Ok(())
    }
}

impl Default for NonceVault {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_unique_per_key() {
        let mut v = NonceVault::new();
        let a = v.fresh("k1", 12).unwrap();
        let b = v.fresh("k1", 12).unwrap();
        assert_ne!(a, b);
        assert_eq!(a.len(), 12);
    }

    #[test]
    fn remember_detects_reuse() {
        let mut v = NonceVault::new();
        v.remember("k", b"nonce-AAAAAAA").unwrap();
        assert!(v.remember("k", b"nonce-AAAAAAA").is_err());
    }
}

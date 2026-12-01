//! Lab 15-01 — Zeroize-on-drop pattern
//!
//! **WHY:** Secret bytes should not linger in memory after use.
//! **WORKED EXAMPLE:** SecretBox zeros its buffer on Drop (teaching pattern).
//! **HARD MODE:** Wipe; rebuild Drop impl that clears bytes.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

use std::ops::Deref;

#[derive(Clone)]
pub struct SecretBox {
    bytes: Vec<u8>,
}

impl SecretBox {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    pub fn expose(&self) -> &[u8] {
        &self.bytes
    }

    pub fn zeroize(&mut self) {
        for b in &mut self.bytes {
            *b = 0;
        }
    }
}

impl Drop for SecretBox {
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl Deref for SecretBox {
    type Target = [u8];
    fn deref(&self) -> &Self::Target {
        &self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeroize_clears() {
        let mut s = SecretBox::new(b"super-secret".to_vec());
        s.zeroize();
        assert!(s.expose().iter().all(|&b| b == 0));
    }

    #[test]
    fn drop_impl_compiles_and_clears_via_zeroize() {
        // Drop calls zeroize; we assert the explicit path (safe to observe).
        let mut s = SecretBox::new(vec![1, 2, 3, 4]);
        assert_eq!(s.expose(), &[1, 2, 3, 4]);
        s.zeroize();
        assert!(s.expose().iter().all(|&b| b == 0));
        drop(s);
        let again = SecretBox::new(vec![7]);
        assert_eq!(again.expose(), &[7]);
    }
}

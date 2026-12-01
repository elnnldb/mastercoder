//! Lab 06-02 — reuse detector for ciphertext headers
//!
//! **WHY:** Logs/metrics can flag (key_id, nonce) collisions before damage spreads.
//!
//! **WORKED EXAMPLE:** parse header nonce||ct; detect duplicate nonces.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use std::collections::HashSet;

pub struct ReuseDetector {
    nonce_len: usize,
    seen: HashSet<Vec<u8>>,
}

impl ReuseDetector {
    pub fn new(nonce_len: usize) -> Self {
        Self {
            nonce_len,
            seen: HashSet::new(),
        }
    }

    pub fn check_blob(&mut self, blob: &[u8]) -> Result<Vec<u8>, String> {
        if blob.len() < self.nonce_len {
            return Err("short blob".into());
        }
        let nonce = blob[..self.nonce_len].to_vec();
        if self.seen.contains(&nonce) {
            return Err("nonce reuse".into());
        }
        self.seen.insert(nonce.clone());
        Ok(nonce)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_duplicate_header() {
        let mut d = ReuseDetector::new(16);
        let blob = vec![7u8; 40];
        assert!(d.check_blob(&blob).is_ok());
        assert!(d.check_blob(&blob).is_err());
    }

    #[test]
    fn rejects_short() {
        let mut d = ReuseDetector::new(16);
        assert!(d.check_blob(&[1, 2, 3]).is_err());
    }
}

//! Lab 02-02 — nonce reuse detector + AAD binding gate
//! Failure modes: nonce-reuse · empty-nonce · empty-aad-forbidden

use std::collections::HashSet;

#[derive(Default)]
pub struct NonceTracker {
    seen: HashSet<Vec<u8>>,
}

impl NonceTracker {
    pub fn claim(&mut self, nonce: &[u8]) -> Result<(), &'static str> {
        if nonce.is_empty() {
            return Err("empty-nonce");
        }
        if !self.seen.insert(nonce.to_vec()) {
            return Err("nonce-reuse");
        }
        Ok(())
    }
}

pub fn require_aad(aad: &[u8], allow_empty: bool) -> Result<(), &'static str> {
    if aad.is_empty() && !allow_empty {
        return Err("empty-aad-forbidden");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_reuse() {
        let mut t = NonceTracker::default();
        assert!(t.claim(&[1, 2, 3]).is_ok());
        assert_eq!(t.claim(&[1, 2, 3]), Err("nonce-reuse"));
        assert!(t.claim(&[9, 9]).is_ok());
    }

    #[test]
    fn aad_gate() {
        assert_eq!(require_aad(b"", false), Err("empty-aad-forbidden"));
        assert!(require_aad(b"hdr", false).is_ok());
        assert!(require_aad(b"", true).is_ok());
    }
}

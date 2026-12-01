//! Lab 05-01 — AEAD interface
//!
//! **WHY:** Application code should depend on seal/open — not a specific cipher.
//! Swap teaching backend vs `ring` AES-GCM later without rewriting callers.
//!
//! **WORKED EXAMPLE:** trait with seal/open + associated data.
//!
//! **HARD MODE:** blank and rebuild in 48h.

pub trait Aead {
    fn seal(&self, plaintext: &[u8], aad: &[u8], nonce: Option<&[u8]>) -> Result<Vec<u8>, String>;
    fn open(&self, blob: &[u8], aad: &[u8]) -> Result<Vec<u8>, String>;
}

pub fn roundtrip<B: Aead>(box_: &B, msg: &[u8], aad: &[u8]) -> Result<Vec<u8>, String> {
    let sealed = box_.seal(msg, aad, None)?;
    box_.open(&sealed, aad)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_05_02_teaching_hmac_xor::TeachingHmacXorAead;

    #[test]
    fn interface_roundtrip() {
        let box_ = TeachingHmacXorAead::new(b"k".repeat(32)).unwrap();
        let out = roundtrip(&box_, b"hello", b"aad").unwrap();
        assert_eq!(out, b"hello");
    }
}

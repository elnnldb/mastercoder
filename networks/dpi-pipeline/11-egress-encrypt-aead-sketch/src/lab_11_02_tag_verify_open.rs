//! Lab 11-02 — Open with tag verify
//!
//! **WHY:** AEAD open must fail closed on tag mismatch.
//! **WORKED EXAMPLE:** Verify tag then XOR decrypt.
//! **HARD MODE:** Wipe; rebuild `open`.
//! AUTHORIZED LAB ONLY — FIDELITY sketch.

use crate::lab_11_01_seal_with_key_id::{seal, Sealed};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenError {
    BadTag,
    KeyIdMismatch,
}

fn xor_keystream(key: &[u8], nonce: &[u8], data: &[u8]) -> Vec<u8> {
    data.iter()
        .enumerate()
        .map(|(i, b)| b ^ key[i % key.len()] ^ nonce[i % nonce.len()])
        .collect()
}

fn tag8(key: &[u8], aad: &[u8], ciphertext: &[u8]) -> [u8; 8] {
    let mut t = [0u8; 8];
    for (i, b) in aad.iter().chain(ciphertext.iter()).enumerate() {
        t[i % 8] ^= b.wrapping_add(key[i % key.len()]);
    }
    t
}

pub fn open(
    expected_key_id: &str,
    key: &[u8],
    aad: &[u8],
    sealed: &Sealed,
) -> Result<Vec<u8>, OpenError> {
    if sealed.key_id != expected_key_id {
        return Err(OpenError::KeyIdMismatch);
    }
    let expect = tag8(key, aad, &sealed.ciphertext);
    if expect != sealed.tag {
        return Err(OpenError::BadTag);
    }
    Ok(xor_keystream(key, &sealed.nonce, &sealed.ciphertext))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_bad_tag() {
        let key = b"0123456789abcdef";
        let s = seal("kid-1", key, b"nonce-12byte", b"aad", b"secret");
        assert_eq!(open("kid-1", key, b"aad", &s).unwrap(), b"secret");
        let mut bad = s.clone();
        bad.tag[0] ^= 0xff;
        assert_eq!(open("kid-1", key, b"aad", &bad), Err(OpenError::BadTag));
        assert_eq!(open("other", key, b"aad", &s), Err(OpenError::KeyIdMismatch));
    }
}

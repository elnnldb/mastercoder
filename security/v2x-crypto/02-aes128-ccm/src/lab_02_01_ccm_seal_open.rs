//! Lab 02-01 — AES-128-CCM seal / open (1609.2-style)
//! **WHY:** V2X confidential SPDUs use AES-128-CCM, not AES-GCM.
//! Failure modes: bad-key-len · bad-nonce-len · auth-fail

use aes::Aes128;
use ccm::aead::{Aead, KeyInit, Payload};
use ccm::consts::{U12, U16};
use ccm::Ccm;

/// AES-128-CCM with 128-bit tag and 12-byte nonce (common host profile).
pub type Aes128Ccm = Ccm<Aes128, U16, U12>;

pub const KEY_LEN: usize = 16;
pub const NONCE_LEN: usize = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sealed {
    pub ciphertext_and_tag: Vec<u8>,
}

pub fn seal(key: &[u8], nonce: &[u8], aad: &[u8], plaintext: &[u8]) -> Result<Sealed, &'static str> {
    if key.len() != KEY_LEN {
        return Err("bad-key-len");
    }
    if nonce.len() != NONCE_LEN {
        return Err("bad-nonce-len");
    }
    let cipher = Aes128Ccm::new_from_slice(key).map_err(|_| "bad-key")?;
    let nonce_ga = ccm::Nonce::<U12>::from_slice(nonce);
    let ct = cipher
        .encrypt(nonce_ga, Payload { msg: plaintext, aad })
        .map_err(|_| "seal-fail")?;
    Ok(Sealed {
        ciphertext_and_tag: ct,
    })
}

pub fn open(key: &[u8], nonce: &[u8], aad: &[u8], sealed: &Sealed) -> Result<Vec<u8>, &'static str> {
    if key.len() != KEY_LEN {
        return Err("bad-key-len");
    }
    if nonce.len() != NONCE_LEN {
        return Err("bad-nonce-len");
    }
    let cipher = Aes128Ccm::new_from_slice(key).map_err(|_| "bad-key")?;
    let nonce_ga = ccm::Nonce::<U12>::from_slice(nonce);
    cipher
        .decrypt(
            nonce_ga,
            Payload {
                msg: &sealed.ciphertext_and_tag,
                aad,
            },
        )
        .map_err(|_| "auth-fail")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let key = [0x11u8; 16];
        let nonce = [0x22u8; 12];
        let aad = b"spdu-hdr";
        let pt = b"bsm-payload";
        let sealed = seal(&key, &nonce, aad, pt).unwrap();
        assert!(sealed.ciphertext_and_tag.len() > pt.len());
        let out = open(&key, &nonce, aad, &sealed).unwrap();
        assert_eq!(out, pt);
    }

    #[test]
    fn wrong_aad_rejects() {
        let key = [0x11u8; 16];
        let nonce = [0x22u8; 12];
        let sealed = seal(&key, &nonce, b"aad-a", b"pt").unwrap();
        assert_eq!(open(&key, &nonce, b"aad-b", &sealed), Err("auth-fail"));
    }

    #[test]
    fn bad_lengths() {
        assert_eq!(seal(&[0u8; 15], &[0u8; 12], b"", b"x"), Err("bad-key-len"));
        assert_eq!(seal(&[0u8; 16], &[0u8; 11], b"", b"x"), Err("bad-nonce-len"));
    }
}

//! Lab 05-02 — teaching HMAC-then-XOR seal
//!
//! *** NOT FOR PRODUCTION ***
//! Framed teaching demo: XOR with keystream from HMAC counter + HMAC tag.
//! Shows AEAD *shape* (nonce, aad, ciphertext, tag) using `ring` HMAC only.
//! Use AES-GCM / ChaCha20-Poly1305 (`ring::aead`) in real systems.
//!
//! **WHY:** Engineers must recognize the AEAD contract before picking a library.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use crate::lab_05_01_aead_interface::Aead;
use subtle::ConstantTimeEq;
use ring::hmac;
use ring::rand::{SecureRandom, SystemRandom};

/// NOT FOR PROD — teaching only.
pub struct TeachingHmacXorAead {
    key: Vec<u8>,
}

impl TeachingHmacXorAead {
    pub fn new(key: impl AsRef<[u8]>) -> Result<Self, String> {
        let key = key.as_ref().to_vec();
        if key.len() < 32 {
            return Err("key must be >= 32 bytes".into());
        }
        Ok(Self { key })
    }

    fn keystream(&self, nonce: &[u8], length: usize) -> Vec<u8> {
        let mac_key = hmac::Key::new(hmac::HMAC_SHA256, &self.key);
        let mut out = Vec::with_capacity(length);
        let mut counter: u32 = 0;
        while out.len() < length {
            let mut input = nonce.to_vec();
            input.extend_from_slice(&counter.to_be_bytes());
            let block = hmac::sign(&mac_key, &input);
            out.extend_from_slice(block.as_ref());
            counter = counter.wrapping_add(1);
        }
        out.truncate(length);
        out
    }
}

impl Aead for TeachingHmacXorAead {
    fn seal(&self, plaintext: &[u8], aad: &[u8], nonce: Option<&[u8]>) -> Result<Vec<u8>, String> {
        let nonce_owned;
        let nonce = match nonce {
            Some(n) => n,
            None => {
                let rng = SystemRandom::new();
                let mut n = [0u8; 16];
                rng.fill(&mut n).map_err(|_| "CSPRNG failure")?;
                nonce_owned = n;
                &nonce_owned[..]
            }
        };
        if nonce.len() != 16 {
            return Err("nonce must be 16 bytes".into());
        }
        let ks = self.keystream(nonce, plaintext.len());
        let ct: Vec<u8> = plaintext.iter().zip(ks.iter()).map(|(p, k)| p ^ k).collect();
        let mac_key = hmac::Key::new(hmac::HMAC_SHA256, &self.key);
        let mut tag_input = b"TAG".to_vec();
        tag_input.extend_from_slice(aad);
        tag_input.extend_from_slice(nonce);
        tag_input.extend_from_slice(&ct);
        let tag = hmac::sign(&mac_key, &tag_input);
        let mut out = Vec::with_capacity(16 + ct.len() + 32);
        out.extend_from_slice(nonce);
        out.extend_from_slice(&ct);
        out.extend_from_slice(tag.as_ref());
        Ok(out)
    }

    fn open(&self, blob: &[u8], aad: &[u8]) -> Result<Vec<u8>, String> {
        if blob.len() < 16 + 32 {
            return Err("ciphertext too short".into());
        }
        let nonce = &blob[..16];
        let tag = &blob[blob.len() - 32..];
        let ct = &blob[16..blob.len() - 32];
        let mac_key = hmac::Key::new(hmac::HMAC_SHA256, &self.key);
        let mut tag_input = b"TAG".to_vec();
        tag_input.extend_from_slice(aad);
        tag_input.extend_from_slice(nonce);
        tag_input.extend_from_slice(ct);
        let expected = hmac::sign(&mac_key, &tag_input);
        if !bool::from(expected.as_ref().ct_eq(tag)) {
            return Err("authentication failed".into());
        }
        let ks = self.keystream(nonce, ct.len());
        Ok(ct.iter().zip(ks.iter()).map(|(c, k)| c ^ k).collect())
    }
}

pub fn production_note() -> &'static str {
    "Production: use ring::aead (AES-GCM / CHACHA20_POLY1305); never ship TeachingHmacXorAead."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_open_with_aad() {
        let box_ = TeachingHmacXorAead::new([0x42u8; 32]).unwrap();
        let blob = box_.seal(b"payload", b"meta", None).unwrap();
        assert_eq!(box_.open(&blob, b"meta").unwrap(), b"payload");
        assert!(box_.open(&blob, b"wrong").is_err());
    }

    #[test]
    fn rejects_short_key() {
        assert!(TeachingHmacXorAead::new(b"short").is_err());
    }

    #[test]
    fn production_note_mentions_ring() {
        assert!(production_note().contains("ring::aead"));
    }
}

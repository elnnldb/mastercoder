//! Lab 17-01 — Ed25519 keygen + public-key export
//!
//! **WHY:** Modern default for application signatures when you control both ends.
//! Keygen via CSPRNG; store PKCS#8; publish 32-byte public key.
//!
//! **WORKED EXAMPLE:** `Ed25519KeyPair::generate_pkcs8` → `from_pkcs8`.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::rand::SystemRandom;
use ring::signature::{Ed25519KeyPair, KeyPair};

/// Generate an Ed25519 key pair; return (pkcs8_document, public_key_bytes).
pub fn generate_ed25519_keypair() -> Result<(Vec<u8>, Vec<u8>), String> {
    let rng = SystemRandom::new();
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).map_err(|_| "Ed25519 keygen failed")?;
    let key_pair =
        Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).map_err(|_| "Ed25519 PKCS#8 parse failed")?;
    Ok((pkcs8.as_ref().to_vec(), key_pair.public_key().as_ref().to_vec()))
}

/// Reload from PKCS#8.
pub fn load_ed25519_keypair(pkcs8: &[u8]) -> Result<Ed25519KeyPair, String> {
    Ed25519KeyPair::from_pkcs8(pkcs8).map_err(|_| "Ed25519 PKCS#8 load failed".to_string())
}

pub fn ed25519_public_key_len() -> usize {
    32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keygen_exports_32_byte_pubkey() {
        let (pkcs8, pub_bytes) = generate_ed25519_keypair().unwrap();
        assert!(!pkcs8.is_empty());
        assert_eq!(pub_bytes.len(), ed25519_public_key_len());

        let kp = load_ed25519_keypair(&pkcs8).unwrap();
        assert_eq!(kp.public_key().as_ref(), pub_bytes.as_slice());
    }

    #[test]
    fn two_keygens_differ() {
        let (_, a) = generate_ed25519_keypair().unwrap();
        let (_, b) = generate_ed25519_keypair().unwrap();
        assert_ne!(a, b);
    }
}

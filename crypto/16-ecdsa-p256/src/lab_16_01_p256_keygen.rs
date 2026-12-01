//! Lab 16-01 — ECDSA P-256 keygen + public-key export
//!
//! **WHY:** Production systems generate P-256 keys with a CSPRNG, persist PKCS#8,
//! and export the uncompressed public point for peers — never invent curve math.
//!
//! **WORKED EXAMPLE:** `EcdsaKeyPair::generate_pkcs8` → `from_pkcs8` → public bytes.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::rand::SystemRandom;
use ring::signature::{self, EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_ASN1_SIGNING};

/// Generate a P-256 signing key pair; return (pkcs8_document, public_key_bytes).
pub fn generate_p256_keypair() -> Result<(Vec<u8>, Vec<u8>), String> {
    let rng = SystemRandom::new();
    let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &rng)
        .map_err(|_| "P-256 keygen failed")?;
    let key_pair = EcdsaKeyPair::from_pkcs8(
        &ECDSA_P256_SHA256_ASN1_SIGNING,
        pkcs8.as_ref(),
        &rng,
    )
    .map_err(|_| "P-256 PKCS#8 parse failed")?;
    Ok((pkcs8.as_ref().to_vec(), key_pair.public_key().as_ref().to_vec()))
}

/// Reload a key pair from PKCS#8 bytes (what you store after keygen).
pub fn load_p256_keypair(pkcs8: &[u8]) -> Result<EcdsaKeyPair, String> {
    let rng = SystemRandom::new();
    EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, pkcs8, &rng)
        .map_err(|_| "P-256 PKCS#8 load failed".to_string())
}

/// Uncompressed SEC1 public key length for P-256: 0x04 || X || Y = 65 bytes.
pub fn p256_public_key_len() -> usize {
    65
}

#[cfg(test)]
mod tests {
    use super::*;
    use signature::KeyPair;

    #[test]
    fn keygen_exports_uncompressed_pubkey() {
        let (pkcs8, pub_bytes) = generate_p256_keypair().unwrap();
        assert!(!pkcs8.is_empty());
        assert_eq!(pub_bytes.len(), p256_public_key_len());
        assert_eq!(pub_bytes[0], 0x04, "uncompressed point prefix");

        let kp = load_p256_keypair(&pkcs8).unwrap();
        assert_eq!(kp.public_key().as_ref(), pub_bytes.as_slice());
    }

    #[test]
    fn two_keygens_differ() {
        let (_, a) = generate_p256_keypair().unwrap();
        let (_, b) = generate_p256_keypair().unwrap();
        assert_ne!(a, b);
    }
}

//! Lab 16-02 — ECDSA P-256 sign / verify
//!
//! **WHY:** Authenticity without sharing a secret. Verify must reject tampered
//! messages and wrong keys — libraries do pubkey validation during verify.
//!
//! **WORKED EXAMPLE:** sign with ASN.1 ECDSA-P256-SHA256; verify round-trip.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use crate::lab_16_01_p256_keygen::{generate_p256_keypair, load_p256_keypair};
use ring::rand::SystemRandom;
use ring::signature::{KeyPair, UnparsedPublicKey, ECDSA_P256_SHA256_ASN1};

/// Sign `message` with a PKCS#8-encoded P-256 private key.
pub fn p256_sign(pkcs8: &[u8], message: &[u8]) -> Result<Vec<u8>, String> {
    let rng = SystemRandom::new();
    let key_pair = load_p256_keypair(pkcs8)?;
    let sig = key_pair
        .sign(&rng, message)
        .map_err(|_| "P-256 sign failed")?;
    Ok(sig.as_ref().to_vec())
}

/// Verify ASN.1 ECDSA-P256-SHA256 signature against an uncompressed public key.
pub fn p256_verify(public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
    let peer = UnparsedPublicKey::new(&ECDSA_P256_SHA256_ASN1, public_key);
    peer.verify(message, signature).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_verify_roundtrip() {
        let (pkcs8, pub_bytes) = generate_p256_keypair().unwrap();
        let msg = b"ecdsa-p256-lab";
        let sig = p256_sign(&pkcs8, msg).unwrap();
        assert!(!sig.is_empty());
        assert!(p256_verify(&pub_bytes, msg, &sig));
    }

    #[test]
    fn tampered_message_rejects() {
        let (pkcs8, pub_bytes) = generate_p256_keypair().unwrap();
        let sig = p256_sign(&pkcs8, b"good").unwrap();
        assert!(!p256_verify(&pub_bytes, b"evil", &sig));
    }

    #[test]
    fn wrong_key_rejects() {
        let (pkcs8_a, _) = generate_p256_keypair().unwrap();
        let (_, pub_b) = generate_p256_keypair().unwrap();
        let sig = p256_sign(&pkcs8_a, b"msg").unwrap();
        assert!(!p256_verify(&pub_b, b"msg", &sig));
    }

    #[test]
    fn public_key_matches_keypair() {
        let (pkcs8, pub_bytes) = generate_p256_keypair().unwrap();
        let kp = load_p256_keypair(&pkcs8).unwrap();
        assert_eq!(kp.public_key().as_ref(), pub_bytes.as_slice());
    }
}

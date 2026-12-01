//! Lab 17-02 — Ed25519 sign / verify
//!
//! **WHY:** Authenticate messages with a compact, deterministic signature scheme.
//!
//! **WORKED EXAMPLE:** sign → UnparsedPublicKey::verify; reject tamper / wrong key.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use crate::lab_17_01_ed25519_keygen::{generate_ed25519_keypair, load_ed25519_keypair};
use ring::signature::{UnparsedPublicKey, ED25519};

/// Sign `message` with a PKCS#8-encoded Ed25519 private key.
pub fn ed25519_sign(pkcs8: &[u8], message: &[u8]) -> Result<Vec<u8>, String> {
    let key_pair = load_ed25519_keypair(pkcs8)?;
    Ok(key_pair.sign(message).as_ref().to_vec())
}

/// Verify Ed25519 signature against a 32-byte public key.
pub fn ed25519_verify(public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
    let peer = UnparsedPublicKey::new(&ED25519, public_key);
    peer.verify(message, signature).is_ok()
}

pub fn ed25519_signature_len() -> usize {
    64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_verify_roundtrip() {
        let (pkcs8, pub_bytes) = generate_ed25519_keypair().unwrap();
        let msg = b"ed25519-lab";
        let sig = ed25519_sign(&pkcs8, msg).unwrap();
        assert_eq!(sig.len(), ed25519_signature_len());
        assert!(ed25519_verify(&pub_bytes, msg, &sig));
    }

    #[test]
    fn tampered_message_rejects() {
        let (pkcs8, pub_bytes) = generate_ed25519_keypair().unwrap();
        let sig = ed25519_sign(&pkcs8, b"good").unwrap();
        assert!(!ed25519_verify(&pub_bytes, b"evil", &sig));
    }

    #[test]
    fn wrong_key_rejects() {
        let (pkcs8_a, _) = generate_ed25519_keypair().unwrap();
        let (_, pub_b) = generate_ed25519_keypair().unwrap();
        let sig = ed25519_sign(&pkcs8_a, b"msg").unwrap();
        assert!(!ed25519_verify(&pub_b, b"msg", &sig));
    }

    #[test]
    fn reloaded_key_signs() {
        let (pkcs8, pub_bytes) = generate_ed25519_keypair().unwrap();
        let kp = load_ed25519_keypair(&pkcs8).unwrap();
        let sig = kp.sign(b"reload");
        assert!(ed25519_verify(pub_bytes.as_slice(), b"reload", sig.as_ref()));
    }
}

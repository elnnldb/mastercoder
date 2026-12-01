//! Lab 05-01 — ECDSA P-256 sign (1609.2 digest profile: SHA-256)
//! Failure modes: empty-msg-ok · sign-fail

use p256::ecdsa::{signature::Signer, Signature, SigningKey};
use rand_core::OsRng;

pub fn generate_signing_key() -> SigningKey {
    SigningKey::random(&mut OsRng)
}

pub fn sign_p256(sk: &SigningKey, message: &[u8]) -> Result<Signature, &'static str> {
    Ok(sk.sign(message))
}

pub fn verifying_key_sec1(sk: &SigningKey) -> Vec<u8> {
    sk.verifying_key().to_encoded_point(false).as_bytes().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_nonempty() {
        let sk = generate_signing_key();
        let sig = sign_p256(&sk, b"cam-payload").unwrap();
        assert!(!sig.to_bytes().is_empty());
    }

    #[test]
    fn empty_message_allowed() {
        let sk = generate_signing_key();
        assert!(sign_p256(&sk, b"").is_ok());
    }
}

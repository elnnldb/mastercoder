//! Lab 05-02 — ECDSA P-256 verify + digest-profile gate
//! Failure modes: bad-pubkey · sig-invalid · unsupported-hash

use p256::ecdsa::{
    signature::Verifier, Signature, VerifyingKey,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigestProfile {
    Sha256,
    Sha384, // not 1609.2 primary for P-256 labs
}

pub fn require_sha256(profile: DigestProfile) -> Result<(), &'static str> {
    match profile {
        DigestProfile::Sha256 => Ok(()),
        DigestProfile::Sha384 => Err("unsupported-hash"),
    }
}

pub fn verify_p256(pub_sec1: &[u8], message: &[u8], sig: &Signature) -> Result<(), &'static str> {
    let vk = VerifyingKey::from_sec1_bytes(pub_sec1).map_err(|_| "bad-pubkey")?;
    vk.verify(message, sig).map_err(|_| "sig-invalid")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_05_01_p256_sign::{generate_signing_key, sign_p256, verifying_key_sec1};

    #[test]
    fn roundtrip_and_tamper() {
        require_sha256(DigestProfile::Sha256).unwrap();
        let sk = generate_signing_key();
        let pk = verifying_key_sec1(&sk);
        let sig = sign_p256(&sk, b"ok").unwrap();
        assert!(verify_p256(&pk, b"ok", &sig).is_ok());
        assert_eq!(verify_p256(&pk, b"evil", &sig), Err("sig-invalid"));
    }

    #[test]
    fn profile_gate() {
        assert_eq!(require_sha256(DigestProfile::Sha384), Err("unsupported-hash"));
    }

    #[test]
    fn bad_key() {
        let sk = generate_signing_key();
        let sig = sign_p256(&sk, b"x").unwrap();
        assert_eq!(verify_p256(&[1, 2, 3], b"x", &sig), Err("bad-pubkey"));
    }
}

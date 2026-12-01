//! Lab 10-02 — SM2 sign / verify round-trip
//! Failure modes: sig-invalid · empty-distid

use rand_core::OsRng;
use sm2::dsa::signature::{RandomizedSigner, Verifier};
use sm2::dsa::{Signature, SigningKey};

use crate::lab_10_01_sm2_key_distid::sm2_signing_key;

pub fn sm2_sign(sk: &SigningKey, message: &[u8]) -> Result<Signature, &'static str> {
    Ok(sk.sign_with_rng(&mut OsRng, message))
}

pub fn sm2_verify(sk: &SigningKey, message: &[u8], sig: &Signature) -> Result<(), &'static str> {
    sk.verifying_key()
        .verify(message, sig)
        .map_err(|_| "sig-invalid")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_tamper() {
        let sk = sm2_signing_key("1234567812345678").unwrap();
        let sig = sm2_sign(&sk, b"cv2x-bsm").unwrap();
        assert!(sm2_verify(&sk, b"cv2x-bsm", &sig).is_ok());
        assert_eq!(sm2_verify(&sk, b"tampered", &sig), Err("sig-invalid"));
    }

    #[test]
    fn empty_distid_blocked_upstream() {
        assert!(crate::lab_10_01_sm2_key_distid::sm2_signing_key("").is_err());
    }
}

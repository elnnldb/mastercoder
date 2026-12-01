//! Lab 06-02 — BrainpoolP256r1 ECDSA-SHA256 sign / verify
//! Failure modes: verify-fail · sign-fail

use openssl::hash::MessageDigest;
use openssl::pkey::{PKey, Private};
use openssl::sign::{Signer, Verifier};

use crate::lab_06_01_bp256_keygen::generate_brainpool_p256r1;

pub fn sign_brainpool(key: &openssl::ec::EcKey<Private>, message: &[u8]) -> Result<Vec<u8>, &'static str> {
    let pkey = PKey::from_ec_key(key.clone()).map_err(|_| "pkey-fail")?;
    let mut signer = Signer::new(MessageDigest::sha256(), &pkey).map_err(|_| "sign-fail")?;
    signer.update(message).map_err(|_| "sign-fail")?;
    signer.sign_to_vec().map_err(|_| "sign-fail")
}

pub fn verify_brainpool(
    key: &openssl::ec::EcKey<Private>,
    message: &[u8],
    signature: &[u8],
) -> Result<(), &'static str> {
    let pkey = PKey::from_ec_key(key.clone()).map_err(|_| "pkey-fail")?;
    let mut verifier = Verifier::new(MessageDigest::sha256(), &pkey).map_err(|_| "verify-fail")?;
    verifier.update(message).map_err(|_| "verify-fail")?;
    match verifier.verify(signature) {
        Ok(true) => Ok(()),
        Ok(false) => Err("verify-fail"),
        Err(_) => Err("verify-fail"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let key = generate_brainpool_p256r1().unwrap();
        let sig = sign_brainpool(&key, b"etsi-cam").unwrap();
        assert!(verify_brainpool(&key, b"etsi-cam", &sig).is_ok());
        assert_eq!(verify_brainpool(&key, b"tampered", &sig), Err("verify-fail"));
    }

    #[test]
    fn wrong_key_rejects() {
        let a = generate_brainpool_p256r1().unwrap();
        let b = generate_brainpool_p256r1().unwrap();
        let sig = sign_brainpool(&a, b"msg").unwrap();
        assert_eq!(verify_brainpool(&b, b"msg", &sig), Err("verify-fail"));
    }
}

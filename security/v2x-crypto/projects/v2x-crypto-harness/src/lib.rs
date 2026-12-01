//! Capstone harness — adversarial gates for V2X crypto suite

use aes::Aes128;
use ccm::aead::{Aead, KeyInit, Payload};
use ccm::consts::{U12, U16}; // U12 = nonce size
use ccm::Ccm;
use openssl::ec::{EcGroup, EcKey};
use openssl::hash::MessageDigest;
use openssl::nid::Nid;
use openssl::pkey::PKey;
use openssl::sign::{Signer, Verifier};
use p256::ecdsa::{signature::{Signer as PSigner, Verifier as PVerifier}, Signature, SigningKey};
use rand_core::OsRng;
use sm2::dsa::signature::{RandomizedSigner, Verifier as Sm2Verifier};
use sm2::dsa::SigningKey as Sm2Sk;
use sm2::SecretKey as Sm2Secret;
use sm3::{Digest, Sm3};
use sm4::Sm4;
use cipher::{BlockDecrypt, BlockEncrypt, KeyInit as _};
use std::collections::HashSet;

type Aes128Ccm = Ccm<Aes128, U16, U12>;

pub fn ccm_rejects_tamper() -> bool {
    let key = [9u8; 16];
    let nonce = [1u8; 12];
    let c = Aes128Ccm::new_from_slice(&key).unwrap();
    let n = ccm::Nonce::<U12>::from_slice(&nonce);
    let mut ct = c
        .encrypt(n, Payload { msg: b"ok", aad: b"a" })
        .unwrap();
    ct[0] ^= 0xff;
    c.decrypt(n, Payload { msg: &ct, aad: b"a" }).is_err()
}

pub fn nonce_reuse_detected(nonces: &[[u8; 12]]) -> bool {
    let mut s = HashSet::new();
    for n in nonces {
        if !s.insert(*n) {
            return true;
        }
    }
    false
}

pub fn ecdsa_p256_ok() -> bool {
    let sk = SigningKey::random(&mut OsRng);
    let sig: Signature = sk.sign(b"harness");
    sk.verifying_key().verify(b"harness", &sig).is_ok()
}

pub fn brainpool_ok() -> bool {
    let group = EcGroup::from_curve_name(Nid::BRAINPOOL_P256R1).unwrap();
    let key = EcKey::generate(&group).unwrap();
    let pkey = PKey::from_ec_key(key).unwrap();
    let mut signer = Signer::new(MessageDigest::sha256(), &pkey).unwrap();
    signer.update(b"bp").unwrap();
    let sig = signer.sign_to_vec().unwrap();
    let mut v = Verifier::new(MessageDigest::sha256(), &pkey).unwrap();
    v.update(b"bp").unwrap();
    v.verify(&sig).unwrap()
}

pub fn sm_suite_ok() -> bool {
    let dig = Sm3::digest(b"x");
    assert_eq!(dig.len(), 32);
    let sm4 = Sm4::new_from_slice(&[3u8; 16]).unwrap();
    let mut b = [0u8; 16].into();
    sm4.encrypt_block(&mut b);
    sm4.decrypt_block(&mut b);
    let dist = "1234567812345678";
    let sk = Sm2Secret::random(&mut OsRng);
    let ssk = Sm2Sk::new(dist, &sk).unwrap();
    let sig = ssk.sign_with_rng(&mut OsRng, b"m");
    ssk.verifying_key().verify(b"m", &sig).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adversarial() {
        assert!(ccm_rejects_tamper());
        assert!(nonce_reuse_detected(&[[1u8; 12], [2u8; 12], [1u8; 12]]));
        assert!(!nonce_reuse_detected(&[[1u8; 12], [2u8; 12]]));
        assert!(ecdsa_p256_ok());
        assert!(brainpool_ok());
        assert!(sm_suite_ok());
    }
}

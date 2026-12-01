//! Lab 04-02 — ECIES-1609 teaching open
//! Failure modes: bad-eph · auth-fail · wrong-recipient

use aes::Aes128;
use ccm::aead::{Aead, KeyInit, Payload};
use ccm::consts::{U12, U16};
use ccm::Ccm;
use hkdf::Hkdf;
use p256::{PublicKey, SecretKey};
use sha2::Sha256;

use crate::lab_04_01_ecies_seal::{ecies_seal, random_recipient_keypair, EciesCiphertext};

type Aes128Ccm = Ccm<Aes128, U16, U12>;

fn derive_key_material(shared: &[u8], info: &[u8]) -> Result<[u8; 28], &'static str> {
    let hk = Hkdf::<Sha256>::new(None, shared);
    let mut okm = [0u8; 28];
    hk.expand(info, &mut okm).map_err(|_| "kdf-fail")?;
    Ok(okm)
}

pub fn ecies_open(
    recipient_sk: &SecretKey,
    aad: &[u8],
    sealed: &EciesCiphertext,
) -> Result<Vec<u8>, &'static str> {
    let eph_pk = PublicKey::from_sec1_bytes(&sealed.ephemeral_pub_sec1).map_err(|_| "bad-eph")?;
    let shared = p256::ecdh::diffie_hellman(recipient_sk.to_nonzero_scalar(), eph_pk.as_affine());
    let material = derive_key_material(shared.raw_secret_bytes(), b"v2x-ecies-1609-teach")?;
    let (key, _) = material.split_at(16);
    let cipher = Aes128Ccm::new_from_slice(key).map_err(|_| "bad-key")?;
    let nonce_ga = ccm::Nonce::<U12>::from_slice(&sealed.nonce);
    cipher
        .decrypt(
            nonce_ga,
            Payload {
                msg: &sealed.ciphertext_and_tag,
                aad,
            },
        )
        .map_err(|_| "auth-fail")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let (sk, pk) = random_recipient_keypair();
        let sealed = ecies_seal(&pk, b"hdr", b"payload-42").unwrap();
        let pt = ecies_open(&sk, b"hdr", &sealed).unwrap();
        assert_eq!(pt, b"payload-42");
    }

    #[test]
    fn wrong_recipient_fails() {
        let (_sk, pk) = random_recipient_keypair();
        let sealed = ecies_seal(&pk, b"hdr", b"payload").unwrap();
        let (other, _) = random_recipient_keypair();
        assert_eq!(ecies_open(&other, b"hdr", &sealed), Err("auth-fail"));
    }

    #[test]
    fn wrong_aad_fails() {
        let (sk, pk) = random_recipient_keypair();
        let sealed = ecies_seal(&pk, b"aad-a", b"payload").unwrap();
        assert_eq!(ecies_open(&sk, b"aad-b", &sealed), Err("auth-fail"));
    }
}

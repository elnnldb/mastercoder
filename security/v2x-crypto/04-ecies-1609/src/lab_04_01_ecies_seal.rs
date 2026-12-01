//! Lab 04-01 — ECIES-1609 teaching seal (ECDH P-256 + HKDF + AES-CCM)
//! Failure modes: bad-recipient · kdf-fail · seal-fail

use aes::Aes128;
use ccm::aead::{Aead, KeyInit, Payload};
use ccm::consts::{U12, U16};
use ccm::Ccm;
use elliptic_curve::sec1::ToEncodedPoint;
use hkdf::Hkdf;
use p256::{PublicKey, SecretKey};
use rand_core::OsRng;
use sha2::Sha256;

type Aes128Ccm = Ccm<Aes128, U16, U12>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EciesCiphertext {
    pub ephemeral_pub_sec1: Vec<u8>,
    pub nonce: [u8; 12],
    pub ciphertext_and_tag: Vec<u8>,
}

fn derive_key_material(shared: &[u8], info: &[u8]) -> Result<[u8; 28], &'static str> {
    // 16-byte AES key + 12-byte nonce
    let hk = Hkdf::<Sha256>::new(None, shared);
    let mut okm = [0u8; 28];
    hk.expand(info, &mut okm).map_err(|_| "kdf-fail")?;
    Ok(okm)
}

pub fn ecies_seal(
    recipient_sec1: &[u8],
    aad: &[u8],
    plaintext: &[u8],
) -> Result<EciesCiphertext, &'static str> {
    let recipient = PublicKey::from_sec1_bytes(recipient_sec1).map_err(|_| "bad-recipient")?;
    let eph_sk = SecretKey::random(&mut OsRng);
    let eph_pk = eph_sk.public_key();
    let shared = p256::ecdh::diffie_hellman(eph_sk.to_nonzero_scalar(), recipient.as_affine());
    let material = derive_key_material(shared.raw_secret_bytes(), b"v2x-ecies-1609-teach")?;
    let (key, nonce_bytes) = material.split_at(16);
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(nonce_bytes);

    let cipher = Aes128Ccm::new_from_slice(key).map_err(|_| "bad-key")?;
    let nonce_ga = ccm::Nonce::<U12>::from_slice(&nonce);
    let ct = cipher
        .encrypt(nonce_ga, Payload { msg: plaintext, aad })
        .map_err(|_| "seal-fail")?;

    Ok(EciesCiphertext {
        ephemeral_pub_sec1: eph_pk.to_encoded_point(false).as_bytes().to_vec(),
        nonce,
        ciphertext_and_tag: ct,
    })
}

pub fn random_recipient_keypair() -> (SecretKey, Vec<u8>) {
    let sk = SecretKey::random(&mut OsRng);
    let pk = sk.public_key().to_encoded_point(false).as_bytes().to_vec();
    (sk, pk)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_produces_eph_and_ct() {
        let (_sk, pk) = random_recipient_keypair();
        let ct = ecies_seal(&pk, b"aad", b"secret-bsm").unwrap();
        assert!(ct.ephemeral_pub_sec1.len() >= 65);
        assert!(!ct.ciphertext_and_tag.is_empty());
    }

    #[test]
    fn bad_recipient() {
        assert_eq!(ecies_seal(&[0u8; 16], b"", b"x"), Err("bad-recipient"));
    }
}

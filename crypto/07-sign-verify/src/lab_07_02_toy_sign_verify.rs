//! Lab 07-02 — toy hash-then-sign / verify
//!
//! *** NOT FOR PRODUCTION ***
//! Educational RSA on a SHA-256 digest reduced modulo n. Insecure padding.
//!
//! **WHY:** Mental model of sign = private exponentiation; verify = public.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use crate::lab_07_01_toy_rsa_keys::ToyRsaKeyPair;
use ring::digest::{digest, SHA256};

fn digest_int(msg: &[u8], n: u64) -> u64 {
    let h = digest(&SHA256, msg);
    let mut acc = 0u128;
    for b in h.as_ref() {
        acc = ((acc << 8) | u128::from(*b)) % u128::from(n);
    }
    acc as u64
}

fn mod_pow(base: u64, mut exp: u64, modulus: u64) -> u64 {
    if modulus == 1 {
        return 0;
    }
    let mut result = 1u128;
    let m = u128::from(modulus);
    let mut b = u128::from(base % modulus);
    while exp > 0 {
        if exp & 1 == 1 {
            result = (result * b) % m;
        }
        b = (b * b) % m;
        exp >>= 1;
    }
    result as u64
}

pub fn toy_sign(kp: &ToyRsaKeyPair, msg: &[u8]) -> u64 {
    let m = digest_int(msg, kp.n);
    mod_pow(m, kp.d, kp.n)
}

pub fn toy_verify(kp: &ToyRsaKeyPair, msg: &[u8], sig: u64) -> bool {
    let m = digest_int(msg, kp.n);
    mod_pow(sig, kp.e, kp.n) == m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_07_01_toy_rsa_keys::toy_rsa_keygen;

    #[test]
    fn sign_verify_roundtrip() {
        let kp = toy_rsa_keygen(61, 53, 17).unwrap();
        let sig = toy_sign(&kp, b"hello");
        assert!(toy_verify(&kp, b"hello", sig));
        assert!(!toy_verify(&kp, b"hallo", sig));
    }
}

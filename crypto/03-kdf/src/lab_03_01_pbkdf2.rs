//! Lab 03-01 — PBKDF2 derive
//!
//! **WHY:** Password verifiers need salt + iteration count. PBKDF2 is widely available.
//!
//! **WORKED EXAMPLE:** derive 32-byte key; wrong password differs.
//!
//! **HARD MODE:** blank and rebuild in 48h.
//!
//! NOTE: 100_000 iterations is a teaching default — tune for your threat model in prod.

use subtle::ConstantTimeEq;
use ring::pbkdf2;
use std::num::NonZeroU32;

pub fn pbkdf2_sha256(password: &str, salt: &[u8], iterations: u32, dklen: usize) -> Vec<u8> {
    let iters = NonZeroU32::new(iterations).expect("iterations > 0");
    let mut out = vec![0u8; dklen];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        iters,
        salt,
        password.as_bytes(),
        &mut out,
    );
    out
}

pub fn verify_password(password: &str, salt: &[u8], expected: &[u8], iterations: u32) -> bool {
    let got = pbkdf2_sha256(password, salt, iterations, expected.len());
    bool::from(got.ct_eq(expected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_and_verify() {
        let salt = b"sodium-chloride";
        let dk = pbkdf2_sha256("correct horse", salt, 10_000, 32);
        assert_eq!(dk.len(), 32);
        assert!(verify_password("correct horse", salt, &dk, 10_000));
        assert!(!verify_password("wrong", salt, &dk, 10_000));
    }

    #[test]
    fn different_salt_differs() {
        let a = pbkdf2_sha256("pw", b"salt-a", 1000, 16);
        let b = pbkdf2_sha256("pw", b"salt-b", 1000, 16);
        assert_ne!(a, b);
    }
}

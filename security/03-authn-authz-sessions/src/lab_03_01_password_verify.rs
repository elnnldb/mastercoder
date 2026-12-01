//! Lab 03-01 — Timing-safe password verify
//!
//! **WHY:** Use constant-time compare; store salted hashes, never plaintext.
//! **WORKED EXAMPLE:** verify(stored, candidate) True only on match.
//! **HARD MODE:** Rebuild verify without == on secrets.
//! DEFENSIVE ONLY.

use ring::{digest, pbkdf2};
use std::num::NonZeroU32;

const ITERS: u32 = 100_000;

pub fn hash_password(password: &str, salt: Option<&[u8]>) -> (Vec<u8>, Vec<u8>) {
    let salt_owned: Vec<u8> = match salt {
        Some(s) => s.to_vec(),
        None => {
            let mut buf = [0u8; 16];
            getrandom::getrandom(&mut buf).expect("rng");
            buf.to_vec()
        }
    };
    let mut digest_out = [0u8; digest::SHA256_OUTPUT_LEN];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(ITERS).unwrap(),
        &salt_owned,
        password.as_bytes(),
        &mut digest_out,
    );
    (salt_owned, digest_out.to_vec())
}

pub fn verify_password(password: &str, salt: &[u8], expected: &[u8]) -> bool {
    pbkdf2::verify(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(ITERS).unwrap(),
        salt,
        password.as_bytes(),
        expected,
    )
    .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let (salt, digest) = hash_password("correct horse", None);
        assert!(verify_password("correct horse", &salt, &digest));
        assert!(!verify_password("wrong", &salt, &digest));
    }

    #[test]
    fn deterministic_with_salt() {
        let salt = b"0123456789abcdef";
        let (_, d1) = hash_password("x", Some(salt));
        let (_, d2) = hash_password("x", Some(salt));
        assert_eq!(d1, d2);
    }
}

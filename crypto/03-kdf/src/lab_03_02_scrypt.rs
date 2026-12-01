//! Lab 03-02 — scrypt derive
//!
//! **WHY:** scrypt adds memory hardness vs PBKDF2.
//!
//! **WORKED EXAMPLE:** tiny N for tests; document production params separately.
//!
//! **HARD MODE:** blank and rebuild in 48h.
//!
//! NOTE: Test params are intentionally small — **NOT production parameters**.
//! Production often starts around N=2^15+, r=8, p=1 (or prefer Argon2id).

use scrypt::{scrypt, ScryptParams};
use subtle::ConstantTimeEq;

pub fn scrypt_derive(
    password: &str,
    salt: &[u8],
    log_n: u8,
    r: u32,
    p: u32,
    dklen: usize,
) -> Result<Vec<u8>, String> {
    let params = ScryptParams::new(log_n, r, p).map_err(|_| "invalid scrypt params")?;
    let mut out = vec![0u8; dklen];
    scrypt(password.as_bytes(), salt, &params, &mut out).map_err(|_| "invalid output len")?;
    Ok(out)
}

pub fn verify_scrypt(
    password: &str,
    salt: &[u8],
    expected: &[u8],
    log_n: u8,
    r: u32,
    p: u32,
) -> bool {
    match scrypt_derive(password, salt, log_n, r, p, expected.len()) {
        Ok(got) => bool::from(got.ct_eq(expected)),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiny_params_roundtrip() {
        // log_n=4 → N=16 — teaching only
        let salt = b"scrypt-salt";
        let dk = scrypt_derive("hunter2", salt, 4, 1, 1, 32).expect("params");
        assert_eq!(dk.len(), 32);
        assert!(verify_scrypt("hunter2", salt, &dk, 4, 1, 1));
        assert!(!verify_scrypt("nope", salt, &dk, 4, 1, 1));
    }
}

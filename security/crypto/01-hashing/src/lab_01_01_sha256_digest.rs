//! Lab 01-01 — SHA-256 digest
//!
//! **WHY:** Content-addressing and integrity checks start with collision-resistant hashes.
//! Hashes are not MACs — anyone can recompute them.
//!
//! **WORKED EXAMPLE:** sha256(b"abc") known test vector.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::digest::{digest, SHA256};

pub fn sha256_hex(data: &[u8]) -> String {
    let d = digest(&SHA256, data);
    d.as_ref().iter().map(|b| format!("{:02x}", b)).collect()
}

/// Integrity check: compare digests of two payloads.
pub fn digests_equal(a: &[u8], b: &[u8]) -> bool {
    sha256_hex(a) == sha256_hex(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nist_abc() {
        // FIPS 180-4 example
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn integrity_detects_change() {
        assert!(digests_equal(b"same", b"same"));
        assert!(!digests_equal(b"same", b"samx"));
    }
}

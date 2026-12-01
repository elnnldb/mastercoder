//! Lab 14-01 — Artifact checksum
//!
//! **WHY:** Release attestation starts with a stable digest of the artifact bytes.
//! **WORKED EXAMPLE:** SHA-256 hex of payload; verify matches.
//! **HARD MODE:** Rebuild checksum + verify without looking.
//! DEFENSIVE ONLY — integrity of what you ship.

use sha2::{Digest, Sha256};

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

pub fn verify(bytes: &[u8], expected_hex: &str) -> bool {
    sha256_hex(bytes).eq_ignore_ascii_case(expected_hex)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vector() {
        // SHA-256("abc")
        let hex = sha256_hex(b"abc");
        assert_eq!(
            hex,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(verify(b"abc", &hex));
    }

    #[test]
    fn tamper_detected() {
        let hex = sha256_hex(b"release-1.0.0");
        assert!(!verify(b"release-1.0.1", &hex));
    }
}

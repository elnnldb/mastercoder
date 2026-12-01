//! Lab 09-02 — Approved algorithm allowlist
//!
//! **WHY:** Prefer allowlists of approved AEAD/KDF/hash over chasing every weak algo.
//! **WORKED EXAMPLE:** ChaCha20-Poly1305 + HKDF-SHA256 pass; RC4 fails.
//! **HARD MODE:** Rebuild allowlist gate from approved sets.
//! DEFENSIVE ONLY.

use std::collections::HashSet;

pub fn approved_aead() -> HashSet<&'static str> {
    HashSet::from(["AES-256-GCM", "AES-128-GCM", "CHACHA20-POLY1305"])
}

pub fn approved_kdf() -> HashSet<&'static str> {
    HashSet::from(["HKDF-SHA256", "HKDF-SHA384", "ARGON2ID", "SCRYPT"])
}

pub fn approved_hash() -> HashSet<&'static str> {
    HashSet::from(["SHA-256", "SHA-384", "SHA-512", "SHA3-256"])
}

pub fn aead_ok(name: &str) -> bool {
    approved_aead().contains(name.to_ascii_uppercase().as_str())
}

pub fn kdf_ok(name: &str) -> bool {
    approved_kdf().contains(name.to_ascii_uppercase().as_str())
}

pub fn hash_ok(name: &str) -> bool {
    approved_hash().contains(name.to_ascii_uppercase().as_str())
}

pub fn suite_ok(aead: &str, kdf: &str, hash: &str) -> bool {
    aead_ok(aead) && kdf_ok(kdf) && hash_ok(hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modern_suite() {
        assert!(suite_ok("CHACHA20-POLY1305", "HKDF-SHA256", "SHA-256"));
    }

    #[test]
    fn rc4_rejected() {
        assert!(!aead_ok("RC4"));
        assert!(!suite_ok("RC4", "HKDF-SHA256", "SHA-256"));
    }
}

//! Lab 18-02 — HKDF-SHA256 derive from X25519 shared secret
//!
//! **WHY:** Raw ECDH output is not a session key. HKDF extracts entropy and
//! expands labeled key material (AEAD key, IV seed, etc.).
//!
//! **WORKED EXAMPLE:** agree → HKDF extract/expand with domain `info` → 32-byte key.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use crate::lab_18_01_x25519_agree::{generate_x25519_ephemeral, x25519_agree};
use ring::hkdf::{KeyType, Salt, HKDF_SHA256};

/// Length marker so `Okm` can fill a fixed-size buffer.
struct OkmLen(usize);

impl KeyType for OkmLen {
    fn len(&self) -> usize {
        self.0
    }
}

/// Derive `out_len` bytes from IKM (e.g. X25519 shared secret) via HKDF-SHA256.
///
/// - `salt`: optional extract salt (empty is allowed; prefer a protocol salt)
/// - `info`: domain-separation / transcript label (required for correct use)
pub fn hkdf_sha256_derive(
    ikm: &[u8],
    salt: &[u8],
    info: &[u8],
    out_len: usize,
) -> Result<Vec<u8>, String> {
    let salt = Salt::new(HKDF_SHA256, salt);
    let prk = salt.extract(ikm);
    let info_parts = [info];
    let okm = prk
        .expand(&info_parts, OkmLen(out_len))
        .map_err(|_| "HKDF expand failed".to_string())?;
    let mut out = vec![0u8; out_len];
    okm.fill(&mut out)
        .map_err(|_| "HKDF fill failed".to_string())?;
    Ok(out)
}

/// End-to-end sketch: X25519 agree then HKDF into a 32-byte session key.
pub fn x25519_session_key(
    my_private: ring::agreement::EphemeralPrivateKey,
    peer_public: &[u8],
    info: &[u8],
) -> Result<Vec<u8>, String> {
    let shared = x25519_agree(my_private, peer_public)?;
    hkdf_sha256_derive(&shared, b"x25519-lab-salt", info, 32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hkdf_is_deterministic() {
        let ikm = [0x42u8; 32];
        let a = hkdf_sha256_derive(&ikm, b"salt", b"session-v1", 32).unwrap();
        let b = hkdf_sha256_derive(&ikm, b"salt", b"session-v1", 32).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.len(), 32);
    }

    #[test]
    fn info_domain_separates() {
        let ikm = [0x11u8; 32];
        let login = hkdf_sha256_derive(&ikm, b"", b"login", 16).unwrap();
        let reset = hkdf_sha256_derive(&ikm, b"", b"reset", 16).unwrap();
        assert_ne!(login, reset);
    }

    #[test]
    fn x25519_then_hkdf_matches_both_sides() {
        let (priv_a, pub_a) = generate_x25519_ephemeral().unwrap();
        let (priv_b, pub_b) = generate_x25519_ephemeral().unwrap();

        let key_a = x25519_session_key(priv_a, &pub_b, b"lab18-channel").unwrap();
        let key_b = x25519_session_key(priv_b, &pub_a, b"lab18-channel").unwrap();
        assert_eq!(key_a, key_b);
        assert_eq!(key_a.len(), 32);
    }

    #[test]
    fn different_info_different_session_keys() {
        let shared = [7u8; 32];
        let a = hkdf_sha256_derive(&shared, b"x25519-lab-salt", b"v1", 32).unwrap();
        let b = hkdf_sha256_derive(&shared, b"x25519-lab-salt", b"v2", 32).unwrap();
        assert_ne!(a, b);
    }
}

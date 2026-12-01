//! Lab 01-01 — Generate PKCE verifier + S256 challenge
//! Failure modes: short-verifier · long-verifier · empty-verifier · bad-charset

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::RngCore;
use sha2::{Digest, Sha256};

/// RFC 7636 unreserved charset for code_verifier.
const UNRESERVED: &[u8] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PkcePair {
    pub verifier: String,
    pub challenge: String,
    pub method: &'static str,
}

pub fn generate_verifier(len: usize) -> Result<String, &'static str> {
    if len < 43 {
        return Err("short-verifier");
    }
    if len > 128 {
        return Err("long-verifier");
    }
    let mut rng = rand::thread_rng();
    let mut out = String::with_capacity(len);
    for _ in 0..len {
        let idx = (rng.next_u32() as usize) % UNRESERVED.len();
        out.push(UNRESERVED[idx] as char);
    }
    Ok(out)
}

pub fn s256_challenge(verifier: &str) -> Result<String, &'static str> {
    validate_verifier(verifier)?;
    let digest = Sha256::digest(verifier.as_bytes());
    Ok(URL_SAFE_NO_PAD.encode(digest))
}

pub fn validate_verifier(verifier: &str) -> Result<(), &'static str> {
    if verifier.is_empty() {
        return Err("empty-verifier");
    }
    if verifier.len() < 43 {
        return Err("short-verifier");
    }
    if verifier.len() > 128 {
        return Err("long-verifier");
    }
    if !verifier
        .bytes()
        .all(|b| UNRESERVED.contains(&b))
    {
        return Err("bad-charset");
    }
    Ok(())
}

pub fn generate_pair(len: usize) -> Result<PkcePair, &'static str> {
    let verifier = generate_verifier(len)?;
    let challenge = s256_challenge(&verifier)?;
    Ok(PkcePair {
        verifier,
        challenge,
        method: "S256",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_s256() {
        let pair = generate_pair(64).unwrap();
        assert_eq!(pair.method, "S256");
        assert_eq!(pair.verifier.len(), 64);
        assert_eq!(pair.challenge, s256_challenge(&pair.verifier).unwrap());
        assert!(!pair.challenge.contains('+'));
        assert!(!pair.challenge.contains('/'));
        assert!(!pair.challenge.contains('='));
    }

    #[test]
    fn rejects_bad_lengths() {
        assert_eq!(generate_verifier(10), Err("short-verifier"));
        assert_eq!(generate_verifier(200), Err("long-verifier"));
        assert_eq!(s256_challenge(""), Err("empty-verifier"));
        assert_eq!(s256_challenge("too-short"), Err("short-verifier"));
    }

    #[test]
    fn rejects_bad_charset() {
        let mut v = "a".repeat(43);
        v.push('!');
        // length 44 but bad char — wait, we need exactly invalid charset with valid len
        let bad = format!("{}!", "a".repeat(42)); // 43 chars, last is !
        assert_eq!(validate_verifier(&bad), Err("bad-charset"));
    }
}

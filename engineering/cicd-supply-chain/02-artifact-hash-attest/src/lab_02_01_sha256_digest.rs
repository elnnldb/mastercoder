//! Lab 02-01 — sha256 digest
//!
//! **WHY:** Artifacts are addressed by content digest, not mutable tags.
//! **WORKED EXAMPLE:** Validate 64-hex SHA-256 digest shape + toy digest.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Digest(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigestError {
    Empty,
    BadLength,
    NonHex,
}

pub fn parse_sha256_hex(s: &str) -> Result<Digest, DigestError> {
    if s.is_empty() {
        return Err(DigestError::Empty);
    }
    if s.len() != 64 {
        return Err(DigestError::BadLength);
    }
    if !s.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(DigestError::NonHex);
    }
    Ok(Digest(s.to_ascii_lowercase()))
}

/// Toy content address — NOT cryptographic SHA-256; structural practice only.
pub fn toy_digest(bytes: &[u8]) -> Digest {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    Digest(format!("{h:016x}") + &format!("{:048x}", bytes.len() as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_64_hex() {
        let d = "a".repeat(64);
        assert!(parse_sha256_hex(&d).is_ok());
    }

    #[test]
    fn rejects_bad() {
        assert_eq!(parse_sha256_hex(""), Err(DigestError::Empty));
        assert_eq!(parse_sha256_hex("abc"), Err(DigestError::BadLength));
        assert_eq!(parse_sha256_hex(&("g".repeat(64))), Err(DigestError::NonHex));
    }

    #[test]
    fn toy_digest_stable() {
        assert_eq!(toy_digest(b"hi"), toy_digest(b"hi"));
        assert_ne!(toy_digest(b"hi"), toy_digest(b"ho"));
        assert_eq!(toy_digest(b"x").0.len(), 64);
    }
}


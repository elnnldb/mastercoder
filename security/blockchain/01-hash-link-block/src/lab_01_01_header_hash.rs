//! Lab 01-01 — block header hash {prev, merkle, nonce}
//!
//! **WHY:** Block identity is the digest of header fields. Linking and PoW both
//! consume this digest; a stable, domain-separated toy hash is enough for labs.
//! **WORKED EXAMPLE:** prev=`p`, merkle=`m`, nonce=7 → deterministic 16-hex digest.

/// Toy FNV-1a 64-bit hash — **not** cryptographic; lab façade only.
pub fn fnv1a64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in data {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeaderErr {
    EmptyPrev,
    EmptyMerkle,
    FieldTooLong { field: &'static str, len: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockHeader {
    pub prev: String,
    pub merkle: String,
    pub nonce: u64,
}

const MAX_FIELD: usize = 128;

impl BlockHeader {
    pub fn new(prev: impl Into<String>, merkle: impl Into<String>, nonce: u64) -> Result<Self, HeaderErr> {
        let prev = prev.into();
        let merkle = merkle.into();
        if prev.is_empty() {
            return Err(HeaderErr::EmptyPrev);
        }
        if merkle.is_empty() {
            return Err(HeaderErr::EmptyMerkle);
        }
        if prev.len() > MAX_FIELD {
            return Err(HeaderErr::FieldTooLong {
                field: "prev",
                len: prev.len(),
            });
        }
        if merkle.len() > MAX_FIELD {
            return Err(HeaderErr::FieldTooLong {
                field: "merkle",
                len: merkle.len(),
            });
        }
        Ok(Self { prev, merkle, nonce })
    }

    /// Canonical serialization for hashing: `prev|merkle|nonce`.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.prev.len() + self.merkle.len() + 24);
        out.extend_from_slice(self.prev.as_bytes());
        out.push(b'|');
        out.extend_from_slice(self.merkle.as_bytes());
        out.push(b'|');
        out.extend_from_slice(&self.nonce.to_le_bytes());
        out
    }

    pub fn digest_u64(&self) -> u64 {
        fnv1a64(&self.canonical_bytes())
    }

    pub fn digest_hex(&self) -> String {
        format!("{:016x}", self.digest_u64())
    }
}

pub fn header_hash(prev: &str, merkle: &str, nonce: u64) -> Result<String, HeaderErr> {
    Ok(BlockHeader::new(prev, merkle, nonce)?.digest_hex())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_digest_and_nonce_sensitivity() {
        let h1 = header_hash("p", "m", 7).unwrap();
        let h2 = header_hash("p", "m", 7).unwrap();
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 16);
        let h3 = header_hash("p", "m", 8).unwrap();
        assert_ne!(h1, h3);
        let hdr = BlockHeader::new("p", "m", 7).unwrap();
        assert!(hdr.canonical_bytes().starts_with(b"p|m|"));
    }

    #[test]
    fn rejects_empty_and_oversized_fields() {
        assert_eq!(header_hash("", "m", 0), Err(HeaderErr::EmptyPrev));
        assert_eq!(header_hash("p", "", 0), Err(HeaderErr::EmptyMerkle));
        let big = "x".repeat(MAX_FIELD + 1);
        assert!(matches!(
            header_hash(&big, "m", 0),
            Err(HeaderErr::FieldTooLong { field: "prev", .. })
        ));
        assert!(matches!(
            BlockHeader::new("p", &big, 1),
            Err(HeaderErr::FieldTooLong { field: "merkle", .. })
        ));
    }
}

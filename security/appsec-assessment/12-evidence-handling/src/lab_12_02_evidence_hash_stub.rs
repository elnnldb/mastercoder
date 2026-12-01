//! Lab 12-02 — Evidence integrity hash (educational stub)
//!
//! **WHY:** Bind artifact bytes to a digest for tamper-evident custody.
//! **WORKED EXAMPLE:** FNV-1a 64-bit stub hash (not cryptographic — teaching structure only).
//! **HARD MODE:** Wipe; rebuild hash + verify helper.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceArtifact {
    pub id: String,
    pub bytes: Vec<u8>,
    pub digest_hex: String,
}

/// Educational non-crypto digest for structure/tests only.
pub fn fnv1a64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in data {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub fn digest_hex(data: &[u8]) -> String {
    format!("{:016x}", fnv1a64(data))
}

pub fn seal(id: &str, bytes: Vec<u8>) -> EvidenceArtifact {
    let digest_hex = digest_hex(&bytes);
    EvidenceArtifact {
        id: id.into(),
        bytes,
        digest_hex,
    }
}

pub fn verify(art: &EvidenceArtifact) -> bool {
    digest_hex(&art.bytes) == art.digest_hex
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_and_verify() {
        let art = seal("EV-2", b"fixture-http-response".to_vec());
        assert!(verify(&art));
    }

    #[test]
    fn tamper_detected() {
        let mut art = seal("EV-2", b"fixture-http-response".to_vec());
        art.bytes.push(b'!');
        assert!(!verify(&art));
    }
}

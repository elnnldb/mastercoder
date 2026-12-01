//! Lab 12-02 — Linkage seed as opaque id
//!
//! **WHY:** Linkage values exist for authorized revocation — treat as opaque; never deanonymize.
//! **WORKED EXAMPLE:** Store LinkageSeed as [u8; 16]; equality only; no decode API.
//! **HARD MODE:** Wipe; rebuild LinkageSeed + same_seed alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LinkageSeed(pub [u8; 16]);

pub fn from_bytes(bytes: [u8; 16]) -> LinkageSeed {
    LinkageSeed(bytes)
}

pub fn same_seed(a: &LinkageSeed, b: &LinkageSeed) -> bool {
    a == b
}

/// Defensive: only expose length, never "decode identity."
pub fn opaque_len(seed: &LinkageSeed) -> usize {
    seed.0.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opaque_equality() {
        let a = from_bytes([0x11; 16]);
        let b = from_bytes([0x11; 16]);
        let c = from_bytes([0x22; 16]);
        assert!(same_seed(&a, &b));
        assert!(!same_seed(&a, &c));
        assert_eq!(opaque_len(&a), 16);
    }
}

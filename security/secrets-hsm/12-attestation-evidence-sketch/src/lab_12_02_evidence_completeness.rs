//! Lab 12-02 — Evidence completeness gate
//!
//! **WHY:** Incomplete attestation (empty nonce/quote/measures) must fail closed.
//! **WORKED EXAMPLE:** completeness check before any "trust" decision.
//! **HARD MODE:** Wipe; rebuild gate from Evidence fields alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measurement {
    pub pcr_index: u32,
    pub digest_hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub nonce: Vec<u8>,
    pub measures: Vec<Measurement>,
    pub quote: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceError {
    EmptyNonce,
    NoMeasures,
    EmptyQuote,
    EmptyDigest,
}

pub fn assert_complete(e: &Evidence) -> Result<(), EvidenceError> {
    if e.nonce.is_empty() {
        return Err(EvidenceError::EmptyNonce);
    }
    if e.measures.is_empty() {
        return Err(EvidenceError::NoMeasures);
    }
    if e.quote.is_empty() {
        return Err(EvidenceError::EmptyQuote);
    }
    for m in &e.measures {
        if m.digest_hex.trim().is_empty() {
            return Err(EvidenceError::EmptyDigest);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> Evidence {
        Evidence {
            nonce: b"n".to_vec(),
            measures: vec![Measurement {
                pcr_index: 7,
                digest_hex: "deadbeef".into(),
            }],
            quote: b"q".to_vec(),
        }
    }

    #[test]
    fn complete_ok() {
        assert_eq!(assert_complete(&good()), Ok(()));
    }

    #[test]
    fn empty_nonce_fails() {
        let mut e = good();
        e.nonce.clear();
        assert_eq!(assert_complete(&e), Err(EvidenceError::EmptyNonce));
    }
}

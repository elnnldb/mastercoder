//! Lab 12-01 — Quote / measure fields
//!
//! **WHY:** Attestation evidence is structured (nonce, measures, quote) — treat as data.
//! **WORKED EXAMPLE:** Evidence struct with required fields.
//! **HARD MODE:** Wipe; rebuild Evidence from fields alone.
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

impl Evidence {
    pub fn new(nonce: Vec<u8>, measures: Vec<Measurement>, quote: Vec<u8>) -> Self {
        Self {
            nonce,
            measures,
            quote,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_evidence() {
        let e = Evidence::new(
            b"nonce".to_vec(),
            vec![Measurement {
                pcr_index: 0,
                digest_hex: "aabb".into(),
            }],
            b"quote-bytes".to_vec(),
        );
        assert_eq!(e.measures.len(), 1);
        assert!(!e.quote.is_empty());
    }
}

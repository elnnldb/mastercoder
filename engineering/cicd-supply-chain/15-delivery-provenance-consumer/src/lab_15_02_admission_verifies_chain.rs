//! Lab 15-02 — admission verifies chain
//!
//! **WHY:** Admission verifies the full provenance chain before deploy.
//! **WORKED EXAMPLE:** Incomplete chain → deny.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


use crate::lab_15_01_chain_fields::{chain_complete, ProvenanceChain};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainAdmit {
    Allow,
    Deny,
}

pub fn admit_chain(c: &ProvenanceChain) -> ChainAdmit {
    if chain_complete(c) {
        ChainAdmit::Allow
    } else {
        ChainAdmit::Deny
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies() {
        let ok = ProvenanceChain {
            digest: "d".into(),
            attestation_id: "a".into(),
            builder_id: "b".into(),
            materials_count: 2,
        };
        assert_eq!(admit_chain(&ok), ChainAdmit::Allow);
        let bad = ProvenanceChain {
            attestation_id: String::new(),
            ..ok.clone()
        };
        assert_eq!(admit_chain(&bad), ChainAdmit::Deny);
    }
}


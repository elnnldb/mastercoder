//! Lab 15-01 — chain fields
//!
//! **WHY:** Delivery consumer expects a provenance chain of fields.
//! **WORKED EXAMPLE:** digest → attest → builder → materials.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvenanceChain {
    pub digest: String,
    pub attestation_id: String,
    pub builder_id: String,
    pub materials_count: usize,
}

pub fn chain_complete(c: &ProvenanceChain) -> bool {
    !c.digest.is_empty()
        && !c.attestation_id.is_empty()
        && !c.builder_id.is_empty()
        && c.materials_count > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete() {
        let c = ProvenanceChain {
            digest: "d".into(),
            attestation_id: "a".into(),
            builder_id: "b".into(),
            materials_count: 1,
        };
        assert!(chain_complete(&c));
        assert!(!chain_complete(&ProvenanceChain {
            materials_count: 0,
            ..c
        }));
    }
}


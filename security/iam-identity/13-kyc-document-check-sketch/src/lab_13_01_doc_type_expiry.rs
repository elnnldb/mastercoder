//! Lab 13-01 — Document type + expiry gate
//!
//! **WHY:** Accept only allowed document types that are not expired at check time.
//! **WORKED EXAMPLE:** DocCheck with type allowlist + expiry > now.
//! **HARD MODE:** Wipe; rebuild doc_gate.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocType {
    Passport,
    NationalId,
    DriversLicense,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocMeta {
    pub doc_type: DocType,
    pub expiry_epoch: u64,
}

pub fn doc_gate(doc: &DocMeta, allowed: &[DocType], now: u64) -> Result<(), &'static str> {
    if doc.doc_type == DocType::Unknown || !allowed.contains(&doc.doc_type) {
        return Err("doc_type_not_allowed");
    }
    if doc.expiry_epoch <= now {
        return Err("doc_expired");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_valid_passport() {
        let d = DocMeta {
            doc_type: DocType::Passport,
            expiry_epoch: 2000,
        };
        assert!(doc_gate(&d, &[DocType::Passport, DocType::NationalId], 1000).is_ok());
        assert!(doc_gate(&d, &[DocType::DriversLicense], 1000).is_err());
        let expired = DocMeta {
            doc_type: DocType::Passport,
            expiry_epoch: 1000,
        };
        assert!(doc_gate(&expired, &[DocType::Passport], 1000).is_err());
    }
}

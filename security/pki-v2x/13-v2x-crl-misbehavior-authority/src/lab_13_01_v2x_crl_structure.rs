//! Lab 13-01 — V2X CRL structure
//!
//! **WHY:** V2X CRLs carry linkage / serial entries for fail-closed revoke.
//! **WORKED EXAMPLE:** V2xCrl with series + opaque entry ids.
//! **HARD MODE:** Wipe; rebuild V2xCrl + contains alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2xCrl {
    pub craca_id: [u8; 3],
    pub series: u16,
    pub entries: BTreeSet<[u8; 8]>, // opaque linkage/serial sketches
}

pub fn contains(crl: &V2xCrl, entry: [u8; 8]) -> bool {
    crl.entries.contains(&entry)
}

pub fn insert(crl: &mut V2xCrl, entry: [u8; 8]) {
    crl.entries.insert(entry);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogs_entry() {
        let mut crl = V2xCrl {
            craca_id: [0x01, 0x02, 0x03],
            series: 7,
            entries: BTreeSet::new(),
        };
        let e = [0xAA; 8];
        insert(&mut crl, e);
        assert!(contains(&crl, e));
        assert!(!contains(&crl, [0xBB; 8]));
    }
}

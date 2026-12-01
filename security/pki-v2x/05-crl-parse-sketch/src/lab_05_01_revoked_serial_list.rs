//! Lab 05-01 — Revoked serial list
//!
//! **WHY:** CRLs are lists of serials you must fail-closed against.
//! **WORKED EXAMPLE:** Lookup serial in revoked set.
//! **HARD MODE:** Wipe; rebuild CrlSketch + is_revoked alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrlSketch {
    pub issuer: String,
    pub revoked: BTreeSet<u64>,
}

pub fn is_revoked(crl: &CrlSketch, serial: u64) -> bool {
    crl.revoked.contains(&serial)
}

pub fn add_revoked(crl: &mut CrlSketch, serial: u64) {
    crl.revoked.insert(serial);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_revoked() {
        let mut crl = CrlSketch {
            issuer: "CN=Root".into(),
            revoked: BTreeSet::new(),
        };
        add_revoked(&mut crl, 0x1A2Bu64);
        assert!(is_revoked(&crl, 0x1A2B));
        assert!(!is_revoked(&crl, 99));
    }
}

//! Lab 10-02 — Handling rules by class
//!
//! **WHY:** Each class maps to concrete handling controls.
//! **WORKED EXAMPLE:** restricted → encrypt + need-to-know + no-export.
//! **HARD MODE:** Rebuild rule table.
//! DEFENSIVE ONLY.

use crate::lab_10_01_classify_label::Classification;
use std::collections::{HashMap, HashSet};

fn handling() -> HashMap<Classification, HashSet<&'static str>> {
    HashMap::from([
        (Classification::Public, HashSet::from(["integrity_protect"])),
        (Classification::Internal, HashSet::from(["authn", "integrity_protect"])),
        (
            Classification::Confidential,
            HashSet::from(["authn", "authz", "encrypt_transit", "audit"]),
        ),
        (
            Classification::Restricted,
            HashSet::from([
                "authn",
                "authz",
                "encrypt_transit",
                "encrypt_rest",
                "audit",
                "no_export",
            ]),
        ),
    ])
}

pub fn controls_for(c: Classification) -> HashSet<&'static str> {
    handling().get(&c).cloned().unwrap_or_default()
}

pub fn allows_export(c: Classification) -> bool {
    !controls_for(c).contains("no_export")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restricted() {
        let c = controls_for(Classification::Restricted);
        assert!(c.contains("encrypt_rest") && c.contains("no_export"));
        assert!(!allows_export(Classification::Restricted));
    }

    #[test]
    fn public_export_ok() {
        assert!(allows_export(Classification::Public));
    }
}

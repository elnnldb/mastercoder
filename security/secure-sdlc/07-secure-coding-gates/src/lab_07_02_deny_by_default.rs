//! Lab 07-02 — Deny-by-default field gate
//!
//! **WHY:** Unknown fields must be rejected — allowlists beat blocklists.
//! **WORKED EXAMPLE:** Extra field "is_admin" fails the gate.
//! **HARD MODE:** Rebuild gate from schema keys alone.
//! DEFENSIVE ONLY.

use std::collections::{BTreeMap, BTreeSet};

pub fn allowed_fields() -> BTreeSet<&'static str> {
    BTreeSet::from(["email", "display_name", "locale"])
}

pub fn deny_unknown(input: &BTreeMap<&str, &str>) -> Vec<String> {
    let allow = allowed_fields();
    input
        .keys()
        .filter(|k| !allow.contains(*k))
        .map(|k| (*k).to_string())
        .collect()
}

pub fn gate_pass(input: &BTreeMap<&str, &str>) -> bool {
    deny_unknown(input).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_ok() {
        let mut m = BTreeMap::new();
        m.insert("email", "a@b.co");
        m.insert("locale", "en");
        assert!(gate_pass(&m));
    }

    #[test]
    fn unknown_blocked() {
        let mut m = BTreeMap::new();
        m.insert("email", "a@b.co");
        m.insert("is_admin", "true");
        let bad = deny_unknown(&m);
        assert!(bad.contains(&"is_admin".to_string()));
        assert!(!gate_pass(&m));
    }
}

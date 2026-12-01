//! Lab 09-02 — Allowlist fields for error telemetry
//!
//! **WHY:** Dumping whole structs into logs ships PII.
//! **WORKED EXAMPLE:** Project error fields through an allowlist.
//! **HARD MODE:** Unknown keys dropped; required keys enforced.
//!
//! Failure modes: pii-passthrough · missing-required · empty-allowlist

use std::collections::{BTreeMap, BTreeSet};

pub fn project(
    fields: &BTreeMap<String, String>,
    allow: &BTreeSet<&str>,
    required: &[&str],
) -> Result<BTreeMap<String, String>, &'static str> {
    if allow.is_empty() {
        return Err("empty-allowlist");
    }
    for r in required {
        if !fields.contains_key(*r) {
            return Err("missing-required");
        }
        if !allow.contains(r) {
            return Err("required-not-allowed");
        }
    }
    let mut out = BTreeMap::new();
    for (k, v) in fields {
        if allow.contains(k.as_str()) {
            out.insert(k.clone(), v.clone());
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_pii() {
        let fields = BTreeMap::from([
            ("code".into(), "TIMEOUT".into()),
            ("email".into(), "a@b.c".into()),
        ]);
        let allow = BTreeSet::from(["code", "status"]);
        let out = project(&fields, &allow, &["code"]).unwrap();
        assert_eq!(out.len(), 1);
        assert!(!out.contains_key("email"));
    }

    #[test]
    fn missing_required_closed() {
        let fields = BTreeMap::from([("email".into(), "x".into())]);
        let allow = BTreeSet::from(["code"]);
        assert_eq!(project(&fields, &allow, &["code"]), Err("missing-required"));
    }

    #[test]
    fn empty_allowlist_closed() {
        let fields = BTreeMap::new();
        let allow = BTreeSet::new();
        assert_eq!(project(&fields, &allow, &[]), Err("empty-allowlist"));
    }
}

//! Lab 02-02 — Breaking change detector
//!
//! **WHY:** SemVer major is required when removing or changing public signatures.
//! Adding items is usually minor; identical surface is patch-eligible.
//! **WORKED EXAMPLE:** diff two snapshots → Major / Minor / Patch.
//! **HARD MODE:** rebuild classifier; cite SemVer §4 / §8.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Compat {
    Major,
    Minor,
    Patch,
}

pub fn classify(old: &BTreeMap<String, String>, new: &BTreeMap<String, String>) -> Compat {
    for (path, old_sig) in old {
        match new.get(path) {
            None => return Compat::Major,
            Some(ns) if ns != old_sig => return Compat::Major,
            Some(_) => {}
        }
    }
    for path in new.keys() {
        if !old.contains_key(path) {
            return Compat::Minor;
        }
    }
    Compat::Patch
}

pub fn breaking_paths(old: &BTreeMap<String, String>, new: &BTreeMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    for (path, old_sig) in old {
        match new.get(path) {
            None => out.push(format!("removed:{path}")),
            Some(ns) if ns != old_sig => out.push(format!("changed:{path}")),
            _ => {}
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect()
    }

    #[test]
    fn removal_is_major() {
        let old = map(&[("Client::new", "() -> Client"), ("Error", "enum")]);
        let new = map(&[("Client::new", "() -> Client")]);
        assert_eq!(classify(&old, &new), Compat::Major);
        assert_eq!(breaking_paths(&old, &new), vec!["removed:Error".to_string()]);
    }

    #[test]
    fn add_is_minor() {
        let old = map(&[("Client::new", "() -> Client")]);
        let new = map(&[
            ("Client::new", "() -> Client"),
            ("Client::with_timeout", "(Duration) -> Client"),
        ]);
        assert_eq!(classify(&old, &new), Compat::Minor);
    }

    #[test]
    fn identical_is_patch() {
        let old = map(&[("Client::new", "() -> Client")]);
        let new = map(&[("Client::new", "() -> Client")]);
        assert_eq!(classify(&old, &new), Compat::Patch);
    }

    #[test]
    fn sig_change_is_major() {
        let old = map(&[("Client::new", "() -> Client")]);
        let new = map(&[("Client::new", "(Config) -> Client")]);
        assert_eq!(classify(&old, &new), Compat::Major);
    }
}

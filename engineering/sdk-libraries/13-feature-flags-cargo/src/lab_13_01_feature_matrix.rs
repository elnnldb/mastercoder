//! Lab 13-01 — Feature matrix
//!
//! **WHY:** Cargo features must compose. Document the matrix so optional APIs
//! do not create impossible combos or silent missing symbols.
//! **WORKED EXAMPLE:** FeatureSet resolve + conflict detection.
//! **HARD MODE:** rebuild; model dependency features.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
pub struct FeatureMatrix {
    /// feature → enables
    pub enables: BTreeMap<String, BTreeSet<String>>,
    /// mutually exclusive pairs
    pub conflicts: Vec<(String, String)>,
}

impl FeatureMatrix {
    pub fn resolve(&self, requested: &[&str]) -> Result<BTreeSet<String>, String> {
        let mut out: BTreeSet<String> = BTreeSet::new();
        let mut stack: Vec<String> = requested.iter().map(|s| (*s).to_string()).collect();
        while let Some(f) = stack.pop() {
            if out.insert(f.clone()) {
                if let Some(deps) = self.enables.get(&f) {
                    for d in deps {
                        stack.push(d.clone());
                    }
                }
            }
        }
        for (a, b) in &self.conflicts {
            if out.contains(a) && out.contains(b) {
                return Err(format!("conflict: {a} vs {b}"));
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_transitive() {
        let mut enables = BTreeMap::new();
        enables.insert("full".into(), ["http", "tls"].into_iter().map(String::from).collect());
        enables.insert("http".into(), ["json"].into_iter().map(String::from).collect());
        let m = FeatureMatrix {
            enables,
            conflicts: vec![("native-tls".into(), "rustls".into())],
        };
        let set = m.resolve(&["full"]).unwrap();
        assert!(set.contains("json"));
        assert!(set.contains("tls"));
    }

    #[test]
    fn detects_conflict() {
        let m = FeatureMatrix {
            enables: BTreeMap::new(),
            conflicts: vec![("native-tls".into(), "rustls".into())],
        };
        assert!(m.resolve(&["native-tls", "rustls"]).is_err());
    }
}

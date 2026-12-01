//! Lab 01-01 — Public API map
//!
//! **WHY:** `pub use` re-exports define the documented crate root. A map catches
//! accidental exports and missing façade items before consumers pin them.
//! **WORKED EXAMPLE:** build an export map; find unused declared modules.
//! **HARD MODE:** blank; rebuild a map validator from tests alone.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export {
    pub name: String,
    pub from_module: String,
}

#[derive(Debug, Default)]
pub struct ApiMap {
    pub root: BTreeMap<String, Export>,
}

impl ApiMap {
    pub fn insert(&mut self, root_name: &str, from_module: &str) -> Result<(), String> {
        if self.root.contains_key(root_name) {
            return Err(format!("duplicate export: {root_name}"));
        }
        self.root.insert(
            root_name.to_string(),
            Export {
                name: root_name.to_string(),
                from_module: from_module.to_string(),
            },
        );
        Ok(())
    }

    pub fn modules_used(&self) -> BTreeSet<&str> {
        self.root.values().map(|e| e.from_module.as_str()).collect()
    }

    pub fn missing_from_declared(&self, declared_modules: &[&str]) -> Vec<String> {
        let used = self.modules_used();
        declared_modules
            .iter()
            .filter(|m| !used.contains(**m))
            .map(|m| (*m).to_string())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_duplicate() {
        let mut m = ApiMap::default();
        m.insert("Client", "client").unwrap();
        assert!(m.insert("Client", "other").is_err());
    }

    #[test]
    fn finds_unused_module() {
        let mut m = ApiMap::default();
        m.insert("Client", "client").unwrap();
        m.insert("Error", "error").unwrap();
        let missing = m.missing_from_declared(&["client", "error", "internal"]);
        assert_eq!(missing, vec!["internal".to_string()]);
    }
}

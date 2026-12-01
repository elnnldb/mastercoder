//! Lab 02-01 — API snapshot
//!
//! **WHY:** Breaking-change detection needs a durable snapshot of public items
//! (name + kind + signature digest), not vibes from a PR description.
//! **WORKED EXAMPLE:** serialize a sorted snapshot; stable path ordering.
//! **HARD MODE:** blank; rebuild snapshot equality from tests.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ItemKind {
    Fn,
    Struct,
    Enum,
    Trait,
    Const,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiEntry {
    pub path: String,
    pub kind: ItemKind,
    pub sig: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiSnapshot {
    pub version: String,
    pub entries: BTreeMap<String, ApiEntry>,
}

impl ApiSnapshot {
    pub fn from_entries(version: &str, mut entries: Vec<ApiEntry>) -> Self {
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        let mut map = BTreeMap::new();
        for e in entries {
            map.insert(e.path.clone(), e);
        }
        Self {
            version: version.to_string(),
            entries: map,
        }
    }

    pub fn paths(&self) -> Vec<&str> {
        self.entries.keys().map(|s| s.as_str()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_sorted_stable() {
        let s = ApiSnapshot::from_entries(
            "1.0.0",
            vec![
                ApiEntry {
                    path: "Client::new".into(),
                    kind: ItemKind::Fn,
                    sig: "() -> Client".into(),
                },
                ApiEntry {
                    path: "Client".into(),
                    kind: ItemKind::Struct,
                    sig: "fields:endpoint".into(),
                },
            ],
        );
        assert_eq!(s.paths(), vec!["Client", "Client::new"]);
        assert_eq!(s.version, "1.0.0");
    }
}

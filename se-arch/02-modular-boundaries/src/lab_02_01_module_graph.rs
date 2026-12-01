//! Lab 02-01 — Module dependency graph
//!
//! **WHY:** Boundaries are edges. Model imports as a digraph before cycles appear.
//! **WORKED EXAMPLE:** api→domain←infra; api must not import infra.
//! **HARD MODE:** blank and rebuild.

use std::collections::{HashMap, HashSet};

#[derive(Debug, Default)]
pub struct ModuleGraph {
    edges: HashMap<String, HashSet<String>>,
}

impl ModuleGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, src: &str, dst: &str) -> Result<(), &'static str> {
        if src == dst {
            return Err("self edge");
        }
        self.edges.entry(src.to_string()).or_default().insert(dst.to_string());
        self.edges.entry(dst.to_string()).or_default();
        Ok(())
    }

    pub fn depends_on(&self, src: &str) -> HashSet<String> {
        self.edges.get(src).cloned().unwrap_or_default()
    }

    pub fn modules(&self) -> HashSet<String> {
        self.edges.keys().cloned().collect()
    }

    pub fn layer_ok(&self, src: &str, dst: &str, allowed: &HashMap<&str, HashSet<&str>>) -> bool {
        allowed.get(src).map(|s| s.contains(dst)).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges() {
        let mut g = ModuleGraph::new();
        g.add("api", "domain").unwrap();
        g.add("infra", "domain").unwrap();
        assert_eq!(g.depends_on("api"), HashSet::from(["domain".into()]));
        assert!(g.modules().contains("infra"));
    }

    #[test]
    fn layer_policy() {
        let g = ModuleGraph::new();
        let allowed = HashMap::from([
            ("api", HashSet::from(["domain"])),
            ("infra", HashSet::from(["domain"])),
            ("domain", HashSet::new()),
        ]);
        assert!(g.layer_ok("api", "domain", &allowed));
        assert!(!g.layer_ok("api", "infra", &allowed));
    }
}

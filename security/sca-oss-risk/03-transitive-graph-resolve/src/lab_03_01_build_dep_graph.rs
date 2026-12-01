//! Lab 03-01 — Build dep graph
//!
//! **WHY:** Transitive risk needs an edge list → adjacency model.
//! **WORKED EXAMPLE:** Edges (parent, child) → children_of(root).
//! **HARD MODE:** Wipe; rebuild DepGraph + children_of.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

use std::collections::HashMap;

#[derive(Debug, Default, Clone)]
pub struct DepGraph {
    edges: HashMap<String, Vec<String>>,
}

impl DepGraph {
    pub fn from_edges(edges: &[(&str, &str)]) -> Self {
        let mut g = DepGraph::default();
        for (p, c) in edges {
            g.edges
                .entry((*p).to_string())
                .or_default()
                .push((*c).to_string());
        }
        g
    }

    pub fn children_of(&self, node: &str) -> Vec<&str> {
        self.edges
            .get(node)
            .map(|v| v.iter().map(|s| s.as_str()).collect())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_children() {
        let g = DepGraph::from_edges(&[("root", "a"), ("root", "b"), ("a", "c")]);
        let mut kids = g.children_of("root");
        kids.sort();
        assert_eq!(kids, vec!["a", "b"]);
        assert_eq!(g.children_of("missing"), Vec::<&str>::new());
    }
}

//! Lab 10-02 — Edges labeled with technique IDs
//!
//! **WHY:** Edges carry ATT&CK IDs as taxonomy between assets.
//! **WORKED EXAMPLE:** Path edge validation + simple reachability hop.
//! **HARD MODE:** Wipe; rebuild PathEdge + neighbors.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

use crate::lab_10_01_asset_nodes::AssetNode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathEdge {
    pub from: String,
    pub to: String,
    pub technique_id: String,
}

pub fn valid_edge(e: &PathEdge, nodes: &[AssetNode]) -> bool {
    let tech_ok = e.technique_id.starts_with('T') && e.technique_id.len() >= 5;
    tech_ok
        && nodes.iter().any(|n| n.id == e.from)
        && nodes.iter().any(|n| n.id == e.to)
}

pub fn neighbors<'a>(edges: &'a [PathEdge], from: &str) -> Vec<&'a PathEdge> {
    edges.iter().filter(|e| e.from == from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nodes() -> Vec<AssetNode> {
        vec![
            AssetNode { id: "ws01".into(), kind: "workstation".into(), criticality: 2 },
            AssetNode { id: "srv01".into(), kind: "server".into(), criticality: 4 },
        ]
    }

    #[test]
    fn edge_and_neighbors() {
        let nodes = nodes();
        let e = PathEdge {
            from: "ws01".into(),
            to: "srv01".into(),
            technique_id: "T1021".into(),
        };
        assert!(valid_edge(&e, &nodes));
        let edges = vec![e];
        assert_eq!(neighbors(&edges, "ws01").len(), 1);
        assert!(neighbors(&edges, "srv01").is_empty());
    }

    #[test]
    fn invalid_without_nodes() {
        let e = PathEdge {
            from: "x".into(),
            to: "y".into(),
            technique_id: "T1021".into(),
        };
        assert!(!valid_edge(&e, &[]));
    }
}

//! Lab 10-01 — Asset nodes in attack-path graph
//!
//! **WHY:** Paths are modeled as assets defenders own — not exploit chains.
//! **WORKED EXAMPLE:** Node registry with kind + criticality.
//! **HARD MODE:** Wipe; rebuild AssetNode + lookup.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetNode {
    pub id: String,
    pub kind: String, // workstation | server | idp | cloud_role
    pub criticality: u8, // 1-5
}

pub fn valid_node(n: &AssetNode) -> bool {
    !n.id.is_empty()
        && matches!(n.kind.as_str(), "workstation" | "server" | "idp" | "cloud_role")
        && (1..=5).contains(&n.criticality)
}

pub fn find_node<'a>(nodes: &'a [AssetNode], id: &str) -> Option<&'a AssetNode> {
    nodes.iter().find(|n| n.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nodes() {
        let n = AssetNode {
            id: "ws01".into(),
            kind: "workstation".into(),
            criticality: 2,
        };
        assert!(valid_node(&n));
        let nodes = vec![n];
        assert_eq!(find_node(&nodes, "ws01").unwrap().kind, "workstation");
        assert!(find_node(&nodes, "nope").is_none());
    }
}

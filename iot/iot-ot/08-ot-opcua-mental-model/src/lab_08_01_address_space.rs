//! Lab 08-01 — Address space sketch
//!
//! **WHY:** OPC UA exposes an address space of nodes — not just flat registers.
//! **WORKED EXAMPLE:** add folder/variable nodes; lookup by node id.
//! **HARD MODE:** Wipe; add references; teach NodeId namespaces.
//! Defensive/educational sketch only.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct UaNode {
    pub node_id: String,
    pub browse_name: String,
    pub node_class: String,
    pub value: Option<f64>,
    pub children: Vec<String>,
}

impl UaNode {
    pub fn object(node_id: &str, browse_name: &str) -> Self {
        Self {
            node_id: node_id.into(),
            browse_name: browse_name.into(),
            node_class: "Object".into(),
            value: None,
            children: Vec::new(),
        }
    }
    pub fn variable(node_id: &str, browse_name: &str, value: f64) -> Self {
        Self {
            node_id: node_id.into(),
            browse_name: browse_name.into(),
            node_class: "Variable".into(),
            value: Some(value),
            children: Vec::new(),
        }
    }
}

#[derive(Default)]
pub struct AddressSpace {
    pub nodes: HashMap<String, UaNode>,
}

impl AddressSpace {
    pub fn new() -> Self { Self::default() }
    pub fn add(&mut self, node: UaNode, parent_id: Option<&str>) {
        let id = node.node_id.clone();
        self.nodes.insert(id.clone(), node);
        if let Some(pid) = parent_id {
            self.nodes.get_mut(pid).unwrap().children.push(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn address_space() {
        let mut sp = AddressSpace::new();
        sp.add(UaNode::object("ns=1;i=1", "Plant"), None);
        sp.add(UaNode::variable("ns=1;i=2", "Temp", 20.0), Some("ns=1;i=1"));
        assert_eq!(sp.nodes["ns=1;i=1"].children, vec!["ns=1;i=2".to_string()]);
        assert_eq!(sp.nodes["ns=1;i=2"].value, Some(20.0));
    }
}


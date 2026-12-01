//! Lab 08-02 — Browse + read sketch
//!
//! **WHY:** Clients browse children then read variable values — the OPC UA interaction loop.
//! **WORKED EXAMPLE:** browse folder → child ids; read returns value.
//! **HARD MODE:** Wipe; add subscriptions sketch; teach monitored items.
//! Defensive/educational only.

use crate::lab_08_01_address_space::AddressSpace;

pub fn browse(space: &AddressSpace, node_id: &str) -> Vec<String> {
    space.nodes[node_id].children.clone()
}

pub fn read_value(space: &AddressSpace, node_id: &str) -> Result<f64, &'static str> {
    let node = &space.nodes[node_id];
    if node.node_class != "Variable" {
        return Err("not a variable");
    }
    Ok(node.value.unwrap_or(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_08_01_address_space::UaNode;
    #[test]
    fn browse_read() {
        let mut sp = AddressSpace::new();
        sp.add(UaNode::object("1", "Root"), None);
        sp.add(UaNode::variable("2", "Rpm", 1200.0), Some("1"));
        assert_eq!(browse(&sp, "1"), vec!["2".to_string()]);
        assert_eq!(read_value(&sp, "2").unwrap(), 1200.0);
        assert!(read_value(&sp, "1").is_err());
    }
}


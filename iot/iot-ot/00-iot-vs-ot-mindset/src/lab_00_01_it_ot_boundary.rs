//! Lab 00-01 — IT/OT boundary classification
//!
//! **WHY:** IT optimizes confidentiality/agility; OT prioritizes safety and availability.
//! **WORKED EXAMPLE:** PLC scan = OT; CRM API = IT; historian bridge = boundary.
//! **HARD MODE:** Wipe; map Purdue levels; teach why IT patches cannot freeze a plant.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain { It, Ot, Boundary }

pub fn classify(asset: &str) -> Domain {
    let a = asset.to_lowercase();
    let ot = ["plc", "rtu", "safety_relay", "io_module", "hmi_local"];
    let boundary = ["historian", "edge_gateway", "opc_connector", "dmz_broker"];
    if ot.contains(&a.as_str()) { Domain::Ot }
    else if boundary.contains(&a.as_str()) { Domain::Boundary }
    else { Domain::It }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classify_test() {
        assert_eq!(classify("plc"), Domain::Ot);
        assert_eq!(classify("crm"), Domain::It);
        assert_eq!(classify("edge_gateway"), Domain::Boundary);
    }
}


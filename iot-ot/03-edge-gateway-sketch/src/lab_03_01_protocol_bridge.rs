//! Lab 03-01 — Protocol bridge
//!
//! **WHY:** Gateways translate southbound device frames to northbound cloud topics.
//! **WORKED EXAMPLE:** modbus-like map → mqtt topic payload.
//! **HARD MODE:** Wipe; add batching; teach protocol impedance.

use std::collections::BTreeMap;

pub fn bridge_south_to_mqtt(register_map: &BTreeMap<String, f64>, site: &str) -> Vec<(String, f64)> {
    register_map
        .iter()
        .map(|(name, value)| (format!("{site}/metrics/{name}"), *value))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bridge() {
        let map = BTreeMap::from([("temp".into(), 21.5), ("rpm".into(), 100.0)]);
        let out = bridge_south_to_mqtt(&map, "plant1");
        assert_eq!(out[0].0, "plant1/metrics/rpm");
        assert_eq!(out[1].1, 21.5);
    }
}


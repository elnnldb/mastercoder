//! Lab 14-01 — Plugin → control id map
//!
//! **WHY:** Compliance audits map scanner plugins to control identifiers (CIS-like).
//! **WORKED EXAMPLE:** BTreeMap plugin_id → control_id.
//! **HARD MODE:** Wipe; rebuild ControlMap.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub struct ControlMap {
    plugin_to_control: BTreeMap<u32, String>,
}

impl ControlMap {
    pub fn insert(&mut self, plugin_id: u32, control_id: impl Into<String>) {
        self.plugin_to_control.insert(plugin_id, control_id.into());
    }

    pub fn control_for(&self, plugin_id: u32) -> Option<&str> {
        self.plugin_to_control.get(&plugin_id).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_plugin() {
        let mut m = ControlMap::default();
        m.insert(2000, "CIS-1.1");
        assert_eq!(m.control_for(2000), Some("CIS-1.1"));
        assert!(m.control_for(1).is_none());
    }
}

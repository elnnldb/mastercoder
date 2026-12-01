//! Lab 14-02 — Control coverage from plugins
//!
//! **WHY:** Ops need which controls have at least one failing plugin finding.
//! **WORKED EXAMPLE:** coverage_hits from plugin ids + ControlMap.
//! **HARD MODE:** Wipe; rebuild coverage_hits.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use std::collections::BTreeSet;

use crate::lab_14_01_plugin_control::ControlMap;

pub fn coverage_hits(map: &ControlMap, failing_plugin_ids: &[u32]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for pid in failing_plugin_ids {
        if let Some(c) = map.control_for(*pid) {
            out.insert(c.to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_14_01_plugin_control::ControlMap;

    #[test]
    fn hits() {
        let mut m = ControlMap::default();
        m.insert(1, "CIS-A");
        m.insert(2, "CIS-B");
        m.insert(3, "CIS-A");
        let hits = coverage_hits(&m, &[1, 3, 9]);
        assert_eq!(hits.len(), 1);
        assert!(hits.contains("CIS-A"));
    }
}

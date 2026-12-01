//! Lab 05-02 — Plugin catalog index lookup
//!
//! **WHY:** Finding triage resolves plugin_id → family / severity / CVEs.
//! **WORKED EXAMPLE:** BTreeMap catalog + lookup helpers.
//! **HARD MODE:** Wipe; rebuild PluginCatalog.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use std::collections::BTreeMap;

use crate::lab_05_01_plugin_entry::PluginEntry;

#[derive(Debug, Default)]
pub struct PluginCatalog {
    by_id: BTreeMap<u32, PluginEntry>,
}

impl PluginCatalog {
    pub fn from_entries(entries: Vec<PluginEntry>) -> Self {
        let mut by_id = BTreeMap::new();
        for e in entries {
            by_id.insert(e.plugin_id, e);
        }
        Self { by_id }
    }

    pub fn get(&self, plugin_id: u32) -> Option<&PluginEntry> {
        self.by_id.get(&plugin_id)
    }

    pub fn cves_for(&self, plugin_id: u32) -> Vec<String> {
        self.get(plugin_id)
            .map(|e| e.cves.clone())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_05_01_plugin_entry::{PluginEntry, PluginSeverity};

    #[test]
    fn lookup() {
        let cat = PluginCatalog::from_entries(vec![PluginEntry {
            plugin_id: 1001,
            name: "Synthetic TLS metadata".into(),
            family: "Service Detection".into(),
            severity: PluginSeverity::Medium,
            cves: vec!["CVE-2020-0000".into()],
        }]);
        assert_eq!(cat.get(1001).unwrap().family, "Service Detection");
        assert_eq!(cat.cves_for(1001), vec!["CVE-2020-0000".to_string()]);
        assert!(cat.get(9999).is_none());
    }
}

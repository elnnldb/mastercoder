//! Lab 01-02 — Inventory index
//!
//! **WHY:** Scanners and ops need O(1)-ish lookup by asset id and hostname.
//! **WORKED EXAMPLE:** Build index maps from a Vec of assets.
//! **HARD MODE:** Wipe; rebuild InventoryIndex.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use std::collections::BTreeMap;

use crate::lab_01_01_asset_record::Asset;

#[derive(Debug, Default)]
pub struct InventoryIndex {
    by_id: BTreeMap<String, Asset>,
    by_host: BTreeMap<String, String>,
}

impl InventoryIndex {
    pub fn from_assets(assets: Vec<Asset>) -> Self {
        let mut by_id = BTreeMap::new();
        let mut by_host = BTreeMap::new();
        for a in assets {
            by_host.insert(a.hostname.clone(), a.asset_id.clone());
            by_id.insert(a.asset_id.clone(), a);
        }
        Self { by_id, by_host }
    }

    pub fn get_by_id(&self, id: &str) -> Option<&Asset> {
        self.by_id.get(id)
    }

    pub fn get_by_host(&self, host: &str) -> Option<&Asset> {
        self.by_host.get(host).and_then(|id| self.by_id.get(id))
    }

    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_01_01_asset_record::{Asset, Criticality};

    fn sample() -> InventoryIndex {
        InventoryIndex::from_assets(vec![
            Asset {
                asset_id: "A-1".into(),
                ip: "10.0.0.1".into(),
                hostname: "a.lab".into(),
                criticality: Criticality::Critical,
                owner: "sec".into(),
            },
            Asset {
                asset_id: "A-2".into(),
                ip: "10.0.0.2".into(),
                hostname: "b.lab".into(),
                criticality: Criticality::Low,
                owner: "ops".into(),
            },
        ])
    }

    #[test]
    fn lookup_by_id_and_host() {
        let idx = sample();
        assert_eq!(idx.len(), 2);
        assert_eq!(idx.get_by_id("A-1").unwrap().hostname, "a.lab");
        assert_eq!(idx.get_by_host("b.lab").unwrap().asset_id, "A-2");
        assert!(idx.get_by_host("missing").is_none());
    }
}

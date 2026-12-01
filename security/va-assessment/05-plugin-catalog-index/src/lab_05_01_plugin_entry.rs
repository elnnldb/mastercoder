//! Lab 05-01 — Plugin catalog entry
//!
//! **WHY:** Scanner plugins are metadata catalogs — id, family, severity, CVE list.
//! **WORKED EXAMPLE:** PluginEntry as data (no check logic / no weaponization).
//! **HARD MODE:** Wipe; rebuild PluginEntry.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginSeverity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginEntry {
    pub plugin_id: u32,
    pub name: String,
    pub family: String,
    pub severity: PluginSeverity,
    pub cves: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_shape() {
        let p = PluginEntry {
            plugin_id: 19506,
            name: "Synthetic OS fingerprint metadata".into(),
            family: "General".into(),
            severity: PluginSeverity::Info,
            cves: vec![],
        };
        assert_eq!(p.plugin_id, 19506);
        assert!(p.cves.is_empty());
    }
}

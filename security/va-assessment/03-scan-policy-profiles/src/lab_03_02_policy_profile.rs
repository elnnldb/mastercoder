//! Lab 03-02 — Policy profile structs
//!
//! **WHY:** A scan policy binds kind, plugin families, and auth requirement as data.
//! **WORKED EXAMPLE:** ScanPolicyProfile + validation.
//! **HARD MODE:** Wipe; rebuild profile_valid.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use crate::lab_03_01_policy_kinds::PolicyKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanPolicyProfile {
    pub name: String,
    pub kind: PolicyKind,
    pub plugin_families: Vec<String>,
    pub requires_auth: bool,
}

pub fn profile_valid(p: &ScanPolicyProfile) -> bool {
    if p.name.is_empty() {
        return false;
    }
    match p.kind {
        PolicyKind::Discovery => !p.requires_auth, // discovery is unauth by default in this sketch
        PolicyKind::Vulnerability => !p.plugin_families.is_empty(),
        PolicyKind::Compliance => !p.plugin_families.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vuln_needs_families() {
        let bad = ScanPolicyProfile {
            name: "v".into(),
            kind: PolicyKind::Vulnerability,
            plugin_families: vec![],
            requires_auth: false,
        };
        assert!(!profile_valid(&bad));
        let good = ScanPolicyProfile {
            name: "v".into(),
            kind: PolicyKind::Vulnerability,
            plugin_families: vec!["OS".into()],
            requires_auth: true,
        };
        assert!(profile_valid(&good));
    }

    #[test]
    fn discovery_unauth() {
        let p = ScanPolicyProfile {
            name: "d".into(),
            kind: PolicyKind::Discovery,
            plugin_families: vec![],
            requires_auth: false,
        };
        assert!(profile_valid(&p));
        let mut bad = p.clone();
        bad.requires_auth = true;
        assert!(!profile_valid(&bad));
    }
}

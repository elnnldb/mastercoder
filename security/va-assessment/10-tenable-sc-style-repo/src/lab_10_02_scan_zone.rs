//! Lab 10-02 — Scan zone ↔ repository binding
//!
//! **WHY:** Scan zones define which CIDRs/hosts feed which repository.
//! **WORKED EXAMPLE:** ScanZone binds repo_id + scope list; membership check.
//! **HARD MODE:** Wipe; rebuild ScanZone + host_in_zone.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use crate::lab_10_01_repository::Repository;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanZone {
    pub zone_id: String,
    pub repo_id: String,
    pub hosts: Vec<String>,
}

pub fn host_in_zone(zone: &ScanZone, host: &str) -> bool {
    zone.hosts.iter().any(|h| h == host)
}

pub fn zone_binds_repo(zone: &ScanZone, repo: &Repository) -> bool {
    zone.repo_id == repo.repo_id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn membership_and_binding() {
        let repo = Repository {
            repo_id: "r1".into(),
            name: "Lab".into(),
            org_unit: "lab".into(),
        };
        let zone = ScanZone {
            zone_id: "z1".into(),
            repo_id: "r1".into(),
            hosts: vec!["10.0.0.1".into(), "10.0.0.2".into()],
        };
        assert!(zone_binds_repo(&zone, &repo));
        assert!(host_in_zone(&zone, "10.0.0.2"));
        assert!(!host_in_zone(&zone, "10.0.0.9"));
    }
}

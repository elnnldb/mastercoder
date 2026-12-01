//! Lab 10-01 — Repository mental model (scanner IR)
//!
//! **WHY:** Enterprise scanners group findings into repositories (org / network partitions).
//! **WORKED EXAMPLE:** Repository as data (vendor-neutral mental model).
//! **HARD MODE:** Wipe; rebuild Repository.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    pub repo_id: String,
    pub name: String,
    pub org_unit: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_fields() {
        let r = Repository {
            repo_id: "repo-corp-dmz".into(),
            name: "Corporate DMZ".into(),
            org_unit: "edge".into(),
        };
        assert_eq!(r.repo_id, "repo-corp-dmz");
    }
}

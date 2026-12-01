//! Lab 06-01 — Raw scanner finding fixture
//!
//! **WHY:** Scanner exports emit raw rows that need normalization.
//! **WORKED EXAMPLE:** RawFinding fixture fields (metadata only).
//! **HARD MODE:** Wipe; rebuild RawFinding.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawFinding {
    pub plugin_id: u32,
    pub host: String,
    pub port: Option<u16>,
    pub severity_raw: String,
    pub cve_csv: String,
    pub synopsis: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_shape() {
        let r = RawFinding {
            plugin_id: 42,
            host: "10.0.0.7".into(),
            port: Some(443),
            severity_raw: "High".into(),
            cve_csv: "CVE-2021-0001,CVE-2021-0002".into(),
            synopsis: "Synthetic TLS finding metadata".into(),
        };
        assert_eq!(r.port, Some(443));
    }
}

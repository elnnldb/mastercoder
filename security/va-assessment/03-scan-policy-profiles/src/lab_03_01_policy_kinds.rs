//! Lab 03-01 — Scan policy kinds
//!
//! **WHY:** Enterprise scanners separate discovery, vuln, and compliance policies.
//! **WORKED EXAMPLE:** PolicyKind enum + default port-set label.
//! **HARD MODE:** Wipe; rebuild PolicyKind + default_label.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyKind {
    Discovery,
    Vulnerability,
    Compliance,
}

pub fn default_label(kind: PolicyKind) -> &'static str {
    match kind {
        PolicyKind::Discovery => "discovery-light",
        PolicyKind::Vulnerability => "vuln-full",
        PolicyKind::Compliance => "compliance-cis-sketch",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(default_label(PolicyKind::Discovery), "discovery-light");
        assert_eq!(default_label(PolicyKind::Vulnerability), "vuln-full");
        assert_eq!(default_label(PolicyKind::Compliance), "compliance-cis-sketch");
    }
}

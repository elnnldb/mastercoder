//! Lab 04-01 — Credential present check
//!
//! **WHY:** Authenticated scans need a credential handle — never store real secrets here.
//! **WORKED EXAMPLE:** CredHandle presence gate (fixture id only).
//! **HARD MODE:** Wipe; rebuild cred_present.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredHandle {
    /// Opaque fixture id — NOT a real password/key.
    pub cred_id: String,
    pub realm: String,
}

pub fn cred_present(c: Option<&CredHandle>) -> bool {
    match c {
        Some(h) => !h.cred_id.is_empty() && !h.realm.is_empty(),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn present_and_absent() {
        assert!(!cred_present(None));
        assert!(!cred_present(Some(&CredHandle {
            cred_id: "".into(),
            realm: "ssh".into()
        })));
        assert!(cred_present(Some(&CredHandle {
            cred_id: "cred-fixture-1".into(),
            realm: "ssh".into()
        })));
    }
}

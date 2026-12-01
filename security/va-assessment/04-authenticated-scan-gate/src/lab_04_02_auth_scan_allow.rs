//! Lab 04-02 — Cred + scope → auth scan allow
//!
//! **WHY:** Auth scans require credential present AND target in authorized scope.
//! **WORKED EXAMPLE:** `auth_scan_allowed` fail-closed gate.
//! **HARD MODE:** Wipe; rebuild AuthScanRequest gate.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use crate::lab_04_01_cred_present::{cred_present, CredHandle};

#[derive(Debug, Clone)]
pub struct AuthScanRequest {
    pub target: String,
    pub scope: Vec<String>,
    pub cred: Option<CredHandle>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthGateError {
    MissingCred,
    TargetOutOfScope,
}

pub fn auth_scan_allowed(req: &AuthScanRequest) -> Result<(), AuthGateError> {
    if !cred_present(req.cred.as_ref()) {
        return Err(AuthGateError::MissingCred);
    }
    if !req.scope.iter().any(|s| s == &req.target) {
        return Err(AuthGateError::TargetOutOfScope);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok_req() -> AuthScanRequest {
        AuthScanRequest {
            target: "10.0.0.5".into(),
            scope: vec!["10.0.0.5".into(), "10.0.0.6".into()],
            cred: Some(CredHandle {
                cred_id: "c1".into(),
                realm: "winrm".into(),
            }),
        }
    }

    #[test]
    fn allows_when_cred_and_scope() {
        assert_eq!(auth_scan_allowed(&ok_req()), Ok(()));
    }

    #[test]
    fn blocks_missing_cred() {
        let mut r = ok_req();
        r.cred = None;
        assert_eq!(auth_scan_allowed(&r), Err(AuthGateError::MissingCred));
    }

    #[test]
    fn blocks_out_of_scope() {
        let mut r = ok_req();
        r.target = "10.0.0.99".into();
        assert_eq!(auth_scan_allowed(&r), Err(AuthGateError::TargetOutOfScope));
    }
}

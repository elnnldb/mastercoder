//! Lab 00-02 — RoE / scope fail-closed gate
//!
//! **WHY:** Even with authority, every target must match written RoE scope.
//! **HARD MODE:** Wipe; rebuild exact-match scope + RoE gate.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

use super::lab_00_01_legal_authority_gate::{authority_allows, Authority, AuthorityError};

#[derive(Debug, Clone)]
pub struct Roe {
    pub accepted: bool,
    pub in_scope: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopeError {
    Authority(AuthorityError),
    RoeNotAccepted,
    OutOfScope(String),
}

pub fn target_in_scope(auth: &Authority, roe: &Roe, target: &str) -> Result<(), ScopeError> {
    authority_allows(auth).map_err(ScopeError::Authority)?;
    if !roe.accepted {
        return Err(ScopeError::RoeNotAccepted);
    }
    if roe.in_scope.iter().any(|s| s == target) {
        Ok(())
    } else {
        Err(ScopeError::OutOfScope(target.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auth() -> Authority {
        Authority {
            case_id: "CASE-1".into(),
            warrant_or_consent: true,
            authorized_custodian: "ex".into(),
            systems_or_media: vec!["laptop-1".into()],
        }
    }

    fn roe() -> Roe {
        Roe {
            accepted: true,
            in_scope: vec!["laptop-1".into(), "usb-A".into()],
        }
    }

    #[test]
    fn in_scope_ok() {
        assert_eq!(target_in_scope(&auth(), &roe(), "usb-A"), Ok(()));
    }

    #[test]
    fn out_of_scope_blocked() {
        assert_eq!(
            target_in_scope(&auth(), &roe(), "phone-X"),
            Err(ScopeError::OutOfScope("phone-X".into()))
        );
    }

    #[test]
    fn roe_required() {
        let mut r = roe();
        r.accepted = false;
        assert_eq!(
            target_in_scope(&auth(), &r, "laptop-1"),
            Err(ScopeError::RoeNotAccepted)
        );
    }
}

//! Lab 09-02 — Enrollment vs authorization certs
//!
//! **WHY:** Enrollment proves identity to PKI; authorization enables BSM/CAM use.
//! **WORKED EXAMPLE:** Classify CertRole; only Authorization usable on air.
//! **HARD MODE:** Wipe; rebuild CertRole + air_usable alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CertRole {
    Enrollment,
    Authorization,
}

pub fn air_usable(role: CertRole) -> bool {
    matches!(role, CertRole::Authorization)
}

pub fn can_request_authz(role: CertRole) -> bool {
    matches!(role, CertRole::Enrollment)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles() {
        assert!(!air_usable(CertRole::Enrollment));
        assert!(air_usable(CertRole::Authorization));
        assert!(can_request_authz(CertRole::Enrollment));
        assert!(!can_request_authz(CertRole::Authorization));
    }
}

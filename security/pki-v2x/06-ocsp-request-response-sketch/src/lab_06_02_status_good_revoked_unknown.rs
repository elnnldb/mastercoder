//! Lab 06-02 — OCSP status good / revoked / unknown
//!
//! **WHY:** Fail-closed means unknown ≠ good.
//! **WORKED EXAMPLE:** Map OcspStatus to Allow only for Good.
//! **HARD MODE:** Wipe; rebuild decide alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OcspStatus {
    Good,
    Revoked,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OcspDecision {
    Allow,
    Deny,
}

pub fn decide(status: OcspStatus) -> OcspDecision {
    match status {
        OcspStatus::Good => OcspDecision::Allow,
        OcspStatus::Revoked | OcspStatus::Unknown => OcspDecision::Deny,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_allows() {
        assert_eq!(decide(OcspStatus::Good), OcspDecision::Allow);
    }

    #[test]
    fn unknown_denies() {
        assert_eq!(decide(OcspStatus::Unknown), OcspDecision::Deny);
        assert_eq!(decide(OcspStatus::Revoked), OcspDecision::Deny);
    }
}

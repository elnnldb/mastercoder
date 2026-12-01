//! Lab 06-01 — require attestation
//!
//! **WHY:** Admission requires an attestation attached to the artifact.
//! **WORKED EXAMPLE:** Policy: missing attest → deny.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeployRequest {
    pub image: String,
    pub attestation: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admit {
    Allow,
    Deny,
}

pub fn require_attestation(req: &DeployRequest) -> Admit {
    match &req.attestation {
        Some(a) if !a.is_empty() => Admit::Allow,
        _ => Admit::Deny,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_attest_allows() {
        let r = DeployRequest {
            image: "app@sha256:abc".into(),
            attestation: Some("envelope".into()),
        };
        assert_eq!(require_attestation(&r), Admit::Allow);
    }

    #[test]
    fn without_denies() {
        let r = DeployRequest {
            image: "app@sha256:abc".into(),
            attestation: None,
        };
        assert_eq!(require_attestation(&r), Admit::Deny);
    }
}


//! Lab 06-02 — deploy blocked
//!
//! **WHY:** Deploy path must refuse unattested images.
//! **WORKED EXAMPLE:** compose require_attestation into deploy().
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


use crate::lab_06_01_require_attestation::{require_attestation, Admit, DeployRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeployError {
    BlockedNoAttest,
}

pub fn deploy(req: &DeployRequest) -> Result<String, DeployError> {
    match require_attestation(req) {
        Admit::Allow => Ok(format!("deployed:{}", req.image)),
        Admit::Deny => Err(DeployError::BlockedNoAttest),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocked_without_attest() {
        let r = DeployRequest {
            image: "img".into(),
            attestation: None,
        };
        assert_eq!(deploy(&r), Err(DeployError::BlockedNoAttest));
    }

    #[test]
    fn deploys_with_attest() {
        let r = DeployRequest {
            image: "img".into(),
            attestation: Some("ok".into()),
        };
        assert_eq!(deploy(&r).unwrap(), "deployed:img");
    }
}


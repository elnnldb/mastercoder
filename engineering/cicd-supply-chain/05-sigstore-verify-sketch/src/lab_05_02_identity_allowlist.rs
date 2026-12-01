//! Lab 05-02 — identity allowlist
//!
//! **WHY:** Sigstore identity (issuer/subject) must match an allowlist.
//! **WORKED EXAMPLE:** Structure-only allowlist gate — no key forge.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FulcioIdentity {
    pub issuer: String,
    pub subject: String,
}

pub fn identity_allowed(id: &FulcioIdentity, allow: &[FulcioIdentity]) -> bool {
    allow.iter().any(|a| a.issuer == id.issuer && a.subject == id.subject)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_hit() {
        let allow = vec![FulcioIdentity {
            issuer: "https://token.actions.githubusercontent.com".into(),
            subject: "repo:org/app:ref:refs/heads/main".into(),
        }];
        assert!(identity_allowed(&allow[0], &allow));
    }

    #[test]
    fn miss_blocks() {
        let allow = vec![FulcioIdentity {
            issuer: "https://token.actions.githubusercontent.com".into(),
            subject: "repo:org/app:ref:refs/heads/main".into(),
        }];
        let other = FulcioIdentity {
            issuer: allow[0].issuer.clone(),
            subject: "repo:evil/app:ref:refs/heads/main".into(),
        };
        assert!(!identity_allowed(&other, &allow));
    }
}


//! Lab 12-02 — oidc validate
//!
//! **WHY:** Cloud role assumption validates aud/sub against expected.
//! **WORKED EXAMPLE:** Fail closed on claim mismatch.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


use crate::lab_12_01_oidc_claims::OidcClaims;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimError {
    AudMismatch,
    SubMismatch,
}

pub fn validate_claims(got: &OidcClaims, expect_aud: &str, expect_sub: &str) -> Result<(), ClaimError> {
    if got.aud != expect_aud {
        return Err(ClaimError::AudMismatch);
    }
    if got.sub != expect_sub {
        return Err(ClaimError::SubMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_ok() {
        let c = OidcClaims {
            aud: "sts.amazonaws.com".into(),
            sub: "repo:org/app:ref:refs/heads/main".into(),
            iss: "https://token.actions.githubusercontent.com".into(),
        };
        assert!(validate_claims(&c, "sts.amazonaws.com", "repo:org/app:ref:refs/heads/main").is_ok());
    }

    #[test]
    fn aud_mismatch() {
        let c = OidcClaims {
            aud: "evil".into(),
            sub: "repo:org/app:ref:refs/heads/main".into(),
            iss: "iss".into(),
        };
        assert_eq!(
            validate_claims(&c, "sts.amazonaws.com", "repo:org/app:ref:refs/heads/main"),
            Err(ClaimError::AudMismatch)
        );
    }
}


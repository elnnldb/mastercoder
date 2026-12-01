//! Lab 12-01 — oidc claims
//!
//! **WHY:** OIDC federation trusts aud + sub claims.
//! **WORKED EXAMPLE:** Model token claims structurally.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OidcClaims {
    pub aud: String,
    pub sub: String,
    pub iss: String,
}

pub fn has_required_claims(c: &OidcClaims) -> bool {
    !c.aud.is_empty() && !c.sub.is_empty() && !c.iss.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required() {
        let c = OidcClaims {
            aud: "sts.amazonaws.com".into(),
            sub: "repo:org/app:ref:refs/heads/main".into(),
            iss: "https://token.actions.githubusercontent.com".into(),
        };
        assert!(has_required_claims(&c));
        assert!(!has_required_claims(&OidcClaims {
            aud: String::new(),
            sub: "x".into(),
            iss: "y".into(),
        }));
    }
}


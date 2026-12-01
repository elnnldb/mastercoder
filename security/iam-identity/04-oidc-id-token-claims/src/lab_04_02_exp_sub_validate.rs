//! Lab 04-02 — exp + sub validate
//!
//! **WHY:** Expired or empty-subject ID tokens must fail closed.
//! **WORKED EXAMPLE:** exp > now and non-empty sub.
//! **HARD MODE:** Wipe; rebuild validate_exp_sub.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdTokenClaims {
    pub exp: u64,
    pub sub: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimError {
    Expired,
    EmptySub,
}

pub fn validate_exp_sub(claims: &IdTokenClaims, now: u64) -> Result<(), ClaimError> {
    if claims.sub.trim().is_empty() {
        return Err(ClaimError::EmptySub);
    }
    if claims.exp <= now {
        return Err(ClaimError::Expired);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_fresh_with_sub() {
        let c = IdTokenClaims {
            exp: 2000,
            sub: "u-1".into(),
        };
        assert!(validate_exp_sub(&c, 1000).is_ok());
    }

    #[test]
    fn rejects_expired_or_empty() {
        let expired = IdTokenClaims {
            exp: 1000,
            sub: "u-1".into(),
        };
        assert_eq!(validate_exp_sub(&expired, 1000), Err(ClaimError::Expired));
        let empty = IdTokenClaims {
            exp: 2000,
            sub: " ".into(),
        };
        assert_eq!(validate_exp_sub(&empty, 1000), Err(ClaimError::EmptySub));
    }
}

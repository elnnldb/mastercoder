//! Lab 04-01 — iss + aud validate
//!
//! **WHY:** Accepting tokens from any issuer or any audience is open federation.
//! **WORKED EXAMPLE:** Exact iss match; aud must contain expected client_id.
//! **HARD MODE:** Wipe; rebuild validate_iss_aud.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdTokenClaims {
    pub iss: String,
    pub aud: Vec<String>,
    pub exp: u64,
    pub sub: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimError {
    BadIss,
    BadAud,
}

pub fn validate_iss_aud(
    claims: &IdTokenClaims,
    expected_iss: &str,
    expected_aud: &str,
) -> Result<(), ClaimError> {
    if claims.iss != expected_iss {
        return Err(ClaimError::BadIss);
    }
    if !claims.aud.iter().any(|a| a == expected_aud) {
        return Err(ClaimError::BadAud);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> IdTokenClaims {
        IdTokenClaims {
            iss: "https://idp.example".into(),
            aud: vec!["client-a".into(), "client-b".into()],
            exp: 9_999,
            sub: "u-1".into(),
        }
    }

    #[test]
    fn accepts_matching_iss_aud() {
        assert!(validate_iss_aud(&sample(), "https://idp.example", "client-a").is_ok());
    }

    #[test]
    fn rejects_bad_iss_or_aud() {
        assert_eq!(
            validate_iss_aud(&sample(), "https://evil", "client-a"),
            Err(ClaimError::BadIss)
        );
        assert_eq!(
            validate_iss_aud(&sample(), "https://idp.example", "client-z"),
            Err(ClaimError::BadAud)
        );
    }
}

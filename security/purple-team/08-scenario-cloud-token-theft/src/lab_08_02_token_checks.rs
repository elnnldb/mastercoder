//! Lab 08-02 — Token lifetime / scope hygiene
//!
//! **WHY:** Short-lived, least-privilege tokens reduce blast radius.
//! **WORKED EXAMPLE:** Reject long TTL or wildcard scopes.
//! **HARD MODE:** Wipe; rebuild token hygiene checks.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone)]
pub struct CloudToken {
    pub ttl_seconds: u64,
    pub scopes: Vec<String>,
    pub rotatable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenHygieneError {
    TtlTooLong,
    WildcardScope,
    NotRotatable,
}

const MAX_TTL: u64 = 3600;

pub fn token_hygiene_ok(t: &CloudToken) -> Result<(), TokenHygieneError> {
    if t.ttl_seconds > MAX_TTL {
        return Err(TokenHygieneError::TtlTooLong);
    }
    if t.scopes.iter().any(|s| s == "*" || s.ends_with(":*")) {
        return Err(TokenHygieneError::WildcardScope);
    }
    if !t.rotatable {
        return Err(TokenHygieneError::NotRotatable);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_token() {
        assert_eq!(
            token_hygiene_ok(&CloudToken {
                ttl_seconds: 900,
                scopes: vec!["s3:GetObject".into()],
                rotatable: true,
            }),
            Ok(())
        );
    }

    #[test]
    fn rejects_bad() {
        assert_eq!(
            token_hygiene_ok(&CloudToken {
                ttl_seconds: 10_000,
                scopes: vec!["s3:GetObject".into()],
                rotatable: true,
            }),
            Err(TokenHygieneError::TtlTooLong)
        );
        assert_eq!(
            token_hygiene_ok(&CloudToken {
                ttl_seconds: 60,
                scopes: vec!["*".into()],
                rotatable: true,
            }),
            Err(TokenHygieneError::WildcardScope)
        );
    }
}

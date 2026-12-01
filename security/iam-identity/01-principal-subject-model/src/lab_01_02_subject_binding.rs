//! Lab 01-02 — Subject binding check
//!
//! **WHY:** Tokens and sessions must bind to the expected principal id (sub).
//! **WORKED EXAMPLE:** Accept only when token_sub == principal.id.
//! **HARD MODE:** Wipe; rebuild bind_ok.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Principal {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindError {
    Mismatch,
    EmptySub,
}

pub fn bind_ok(principal: &Principal, token_sub: &str) -> Result<(), BindError> {
    if token_sub.trim().is_empty() {
        return Err(BindError::EmptySub);
    }
    if principal.id == token_sub {
        Ok(())
    } else {
        Err(BindError::Mismatch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binds_matching_sub() {
        let p = Principal { id: "u-1".into() };
        assert!(bind_ok(&p, "u-1").is_ok());
        assert_eq!(bind_ok(&p, "u-2"), Err(BindError::Mismatch));
        assert_eq!(bind_ok(&p, ""), Err(BindError::EmptySub));
    }
}

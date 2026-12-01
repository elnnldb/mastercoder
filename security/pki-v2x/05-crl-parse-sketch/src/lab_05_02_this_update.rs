//! Lab 05-02 — thisUpdate freshness sketch
//!
//! **WHY:** Stale CRLs must not be treated as current truth.
//! **WORKED EXAMPLE:** Reject CRL if thisUpdate older than max_age.
//! **HARD MODE:** Wipe; rebuild freshness_ok alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrlMeta {
    pub this_update: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CrlFreshError {
    Stale,
}

pub fn freshness_ok(meta: &CrlMeta, now: u64, max_age: u64) -> Result<(), CrlFreshError> {
    if now.saturating_sub(meta.this_update) > max_age {
        Err(CrlFreshError::Stale)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_ok() {
        let m = CrlMeta { this_update: 1000 };
        assert!(freshness_ok(&m, 1100, 200).is_ok());
    }

    #[test]
    fn stale_fails() {
        let m = CrlMeta { this_update: 1000 };
        assert_eq!(freshness_ok(&m, 2000, 200), Err(CrlFreshError::Stale));
    }
}

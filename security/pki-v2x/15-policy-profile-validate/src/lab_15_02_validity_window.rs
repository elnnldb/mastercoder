//! Lab 15-02 — Validity window
//!
//! **WHY:** Outside notBefore/notAfter → fail closed.
//! **WORKED EXAMPLE:** now must satisfy not_before <= now < not_after.
//! **HARD MODE:** Wipe; rebuild in_window alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Validity {
    pub not_before: u64,
    pub not_after: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidityError {
    NotYetValid,
    Expired,
    BadRange,
}

pub fn in_window(v: &Validity, now: u64) -> Result<(), ValidityError> {
    if v.not_before >= v.not_after {
        return Err(ValidityError::BadRange);
    }
    if now < v.not_before {
        return Err(ValidityError::NotYetValid);
    }
    if now >= v.not_after {
        return Err(ValidityError::Expired);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inside() {
        let v = Validity { not_before: 100, not_after: 200 };
        assert!(in_window(&v, 150).is_ok());
    }

    #[test]
    fn expired() {
        let v = Validity { not_before: 100, not_after: 200 };
        assert_eq!(in_window(&v, 200), Err(ValidityError::Expired));
    }
}

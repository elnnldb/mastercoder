//! Lab 14-02 — rollback to pin
//!
//! **WHY:** Rollback restores the pinned revision.
//! **WORKED EXAMPLE:** rollback(current, pin) → pin.digest.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


use crate::lab_14_01_revision_pin::RevisionPin;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RollbackError {
    NoPin,
    ServiceMismatch,
}

pub fn rollback(current_service: &str, pin: &RevisionPin) -> Result<String, RollbackError> {
    if pin.digest.is_empty() {
        return Err(RollbackError::NoPin);
    }
    if current_service != pin.service {
        return Err(RollbackError::ServiceMismatch);
    }
    Ok(pin.digest.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rolls_back() {
        let p = RevisionPin {
            service: "api".into(),
            digest: "sha256:good".into(),
        };
        assert_eq!(rollback("api", &p).unwrap(), "sha256:good");
        assert_eq!(rollback("other", &p), Err(RollbackError::ServiceMismatch));
    }
}


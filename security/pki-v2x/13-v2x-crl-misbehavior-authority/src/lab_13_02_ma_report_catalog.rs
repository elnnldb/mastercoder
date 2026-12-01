//! Lab 13-02 — Misbehavior Authority report catalog
//!
//! **WHY:** MA reports are structured evidence catalogs — not attack recipes.
//! **WORKED EXAMPLE:** MaReport with reporter, subject opaque id, reason code.
//! **HARD MODE:** Wipe; rebuild MaReport + validate_report alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaReason {
    ImplausibleSpeed,
    DuplicateMessage,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaReport {
    pub reporter_id: String,
    pub subject_opaque: [u8; 8],
    pub reason: MaReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaError {
    EmptyReporter,
}

pub fn validate_report(r: &MaReport) -> Result<(), MaError> {
    if r.reporter_id.trim().is_empty() {
        Err(MaError::EmptyReporter)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_report() {
        let r = MaReport {
            reporter_id: "rsu-1".into(),
            subject_opaque: [9; 8],
            reason: MaReason::DuplicateMessage,
        };
        assert!(validate_report(&r).is_ok());
    }

    #[test]
    fn empty_reporter_fails() {
        let r = MaReport {
            reporter_id: "".into(),
            subject_opaque: [0; 8],
            reason: MaReason::Other,
        };
        assert_eq!(validate_report(&r), Err(MaError::EmptyReporter));
    }
}

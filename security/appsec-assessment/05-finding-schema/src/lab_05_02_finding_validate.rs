//! Lab 05-02 — Finding validation
//!
//! **WHY:** Incomplete findings block remediation owners and retests.
//! **WORKED EXAMPLE:** require non-empty title, evidence, remediation, and OWASP code.
//! **HARD MODE:** Wipe; rebuild validator.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use super::lab_05_01_finding_struct::Finding;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindingError {
    EmptyTitle,
    EmptyEvidence,
    EmptyRemediation,
    EmptyOwasp,
}

pub fn validate_finding(f: &Finding) -> Result<(), FindingError> {
    if f.title.trim().is_empty() {
        return Err(FindingError::EmptyTitle);
    }
    if f.evidence_stub.trim().is_empty() {
        return Err(FindingError::EmptyEvidence);
    }
    if f.remediation.trim().is_empty() {
        return Err(FindingError::EmptyRemediation);
    }
    if f.owasp_code.trim().is_empty() {
        return Err(FindingError::EmptyOwasp);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::lab_05_01_finding_struct::{sample_finding, Severity};
    use super::*;

    #[test]
    fn sample_ok() {
        assert_eq!(validate_finding(&sample_finding()), Ok(()));
    }

    #[test]
    fn rejects_empty_remediation() {
        let mut f = sample_finding();
        f.remediation.clear();
        assert_eq!(validate_finding(&f), Err(FindingError::EmptyRemediation));
    }

    #[test]
    fn rejects_empty_title() {
        let f = Finding {
            id: "X".into(),
            title: "  ".into(),
            severity: Severity::Low,
            owasp_code: "A05".into(),
            evidence_stub: "e".into(),
            remediation: "r".into(),
        };
        assert_eq!(validate_finding(&f), Err(FindingError::EmptyTitle));
    }
}

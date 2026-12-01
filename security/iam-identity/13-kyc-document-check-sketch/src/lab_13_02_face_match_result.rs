//! Lab 13-02 — Face-match result enum (no biometrics attack content)
//!
//! **WHY:** Downstream policy consumes a *result*, not raw biometric templates.
//! **WORKED EXAMPLE:** FaceMatchResult → overall DocCheckDecision fail-closed.
//! **HARD MODE:** Wipe; rebuild decide_from_match.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceMatchResult {
    Match,
    NoMatch,
    Inconclusive,
    VendorError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocCheckDecision {
    Pass,
    Fail,
    ManualReview,
}

pub fn decide_from_match(r: FaceMatchResult) -> DocCheckDecision {
    match r {
        FaceMatchResult::Match => DocCheckDecision::Pass,
        FaceMatchResult::NoMatch => DocCheckDecision::Fail,
        FaceMatchResult::Inconclusive | FaceMatchResult::VendorError => {
            DocCheckDecision::ManualReview
        }
    }
}

/// Fail-closed: only Pass continues automated verification.
pub fn automated_continue(d: DocCheckDecision) -> bool {
    d == DocCheckDecision::Pass
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_results() {
        assert_eq!(decide_from_match(FaceMatchResult::Match), DocCheckDecision::Pass);
        assert_eq!(decide_from_match(FaceMatchResult::NoMatch), DocCheckDecision::Fail);
        assert_eq!(
            decide_from_match(FaceMatchResult::Inconclusive),
            DocCheckDecision::ManualReview
        );
        assert!(automated_continue(DocCheckDecision::Pass));
        assert!(!automated_continue(DocCheckDecision::ManualReview));
    }
}

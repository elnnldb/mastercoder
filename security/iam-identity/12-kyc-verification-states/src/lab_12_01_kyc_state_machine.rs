//! Lab 12-01 — KYC collect → review → verified/rejected
//!
//! **WHY:** Identity proofing must be an ordered, auditable lifecycle.
//! **WORKED EXAMPLE:** KycState transitions only on valid events.
//! **HARD MODE:** Wipe; rebuild kyc_step.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KycState {
    Idle,
    Collecting,
    InReview,
    Verified,
    Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KycEvent {
    StartCollect,
    SubmitForReview,
    Approve,
    Reject,
}

pub fn kyc_step(s: KycState, e: KycEvent) -> Result<KycState, &'static str> {
    use KycEvent::*;
    use KycState::*;
    match (s, e) {
        (Idle, StartCollect) => Ok(Collecting),
        (Collecting, SubmitForReview) => Ok(InReview),
        (InReview, Approve) => Ok(Verified),
        (InReview, Reject) => Ok(Rejected),
        _ => Err("invalid_transition"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_and_reject_paths() {
        let mut s = KycState::Idle;
        s = kyc_step(s, KycEvent::StartCollect).unwrap();
        s = kyc_step(s, KycEvent::SubmitForReview).unwrap();
        assert_eq!(kyc_step(s, KycEvent::Approve).unwrap(), KycState::Verified);

        let t = KycState::InReview;
        assert_eq!(kyc_step(t, KycEvent::Reject).unwrap(), KycState::Rejected);
        assert!(kyc_step(KycState::Idle, KycEvent::Approve).is_err());
    }
}

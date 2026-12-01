//! Lab 07-02 — Transition gates
//!
//! **WHY:** Illegal transitions (e.g. Revoked → Active) break integrity.
//! **WORKED EXAMPLE:** enroll, activate, renew, revoke with gates.
//! **HARD MODE:** Wipe; rebuild transition alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CertState {
    Requested,
    Active,
    RenewPending,
    Revoked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LifeError {
    IllegalTransition,
}

pub fn transition(from: CertState, to: CertState) -> Result<CertState, LifeError> {
    let ok = matches!(
        (from, to),
        (CertState::Requested, CertState::Active)
            | (CertState::Active, CertState::RenewPending)
            | (CertState::RenewPending, CertState::Active)
            | (CertState::Active, CertState::Revoked)
            | (CertState::RenewPending, CertState::Revoked)
    );
    if ok {
        Ok(to)
    } else {
        Err(LifeError::IllegalTransition)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enroll_activate_revoke() {
        let s = transition(CertState::Requested, CertState::Active).unwrap();
        let s = transition(s, CertState::Revoked).unwrap();
        assert_eq!(s, CertState::Revoked);
    }

    #[test]
    fn revoked_cannot_reactivate() {
        assert_eq!(
            transition(CertState::Revoked, CertState::Active),
            Err(LifeError::IllegalTransition)
        );
    }
}

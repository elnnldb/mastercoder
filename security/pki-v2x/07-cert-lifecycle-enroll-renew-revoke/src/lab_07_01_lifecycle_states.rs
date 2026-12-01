//! Lab 07-01 — Lifecycle states
//!
//! **WHY:** Certs move through explicit states — not "always valid."
//! **WORKED EXAMPLE:** Enum CertState; only Active is usable.
//! **HARD MODE:** Wipe; rebuild CertState + is_usable alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CertState {
    Requested,
    Active,
    RenewPending,
    Revoked,
    Expired,
}

pub fn is_usable(state: CertState) -> bool {
    matches!(state, CertState::Active | CertState::RenewPending)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_usable() {
        assert!(is_usable(CertState::Active));
        assert!(is_usable(CertState::RenewPending));
        assert!(!is_usable(CertState::Revoked));
        assert!(!is_usable(CertState::Requested));
    }
}

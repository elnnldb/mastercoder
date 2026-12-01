//! Lab 09-02 — Sign-count replay gate
//!
//! **WHY:** WebAuthn signCount must strictly increase; equal/less means possible clone/replay.
//! **WORKED EXAMPLE:** Accept only when presented > stored; then update stored.
//! **HARD MODE:** Wipe; rebuild check_and_advance.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredCounter {
    pub credential_id: String,
    pub sign_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CountError {
    ReplayOrClone,
}

pub fn check_and_advance(stored: &mut CredCounter, presented: u32) -> Result<(), CountError> {
    if presented <= stored.sign_count {
        return Err(CountError::ReplayOrClone);
    }
    stored.sign_count = presented;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances_and_rejects_replay() {
        let mut c = CredCounter {
            credential_id: "cred-1".into(),
            sign_count: 5,
        };
        assert!(check_and_advance(&mut c, 6).is_ok());
        assert_eq!(c.sign_count, 6);
        assert_eq!(check_and_advance(&mut c, 6), Err(CountError::ReplayOrClone));
        assert_eq!(check_and_advance(&mut c, 4), Err(CountError::ReplayOrClone));
    }
}

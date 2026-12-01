//! Lab 10-02 — amr step-up gate
//!
//! **WHY:** OIDC `amr` lists methods used; sensitive actions may require specific methods.
//! **WORKED EXAMPLE:** Require that session amr intersects required methods.
//! **HARD MODE:** Wipe; rebuild step_up_needed.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Amr {
    Pwd,
    Otp,
    HwKey,
    Face, // presence as method label only — not biometrics attack content
}

pub fn step_up_needed(session_amr: &[Amr], required: &[Amr]) -> bool {
    if required.is_empty() {
        return false;
    }
    !required.iter().any(|r| session_amr.contains(r))
}

pub fn gate_action(session_amr: &[Amr], required: &[Amr]) -> Result<(), &'static str> {
    if step_up_needed(session_amr, required) {
        Err("step_up_required")
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_hw_key() {
        let need = [Amr::HwKey];
        assert!(gate_action(&[Amr::Pwd, Amr::Otp], &need).is_err());
        assert!(gate_action(&[Amr::Pwd, Amr::HwKey], &need).is_ok());
    }
}

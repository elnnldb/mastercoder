//! Lab 00-01 — Rules of Engagement (RoE) gate
//!
//! **WHY:** No purple/adversarial simulation proceeds without written authorization + RoE.
//! **WORKED EXAMPLE:** `engage_allowed` fails closed without RoE / written auth / scope.
//! **HARD MODE:** Wipe; rebuild gate from Engagement fields alone.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone)]
pub struct Engagement {
    pub client: String,
    pub systems_in_scope: Vec<String>,
    pub start_date: String,
    pub end_date: String,
    pub written_auth: bool,
    pub roe_accepted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateError {
    MissingWrittenAuth,
    RoeNotAccepted,
    EmptyScope,
}

/// Fail closed: engagement forbidden unless written auth AND RoE are true and scope is non-empty.
pub fn engage_allowed(eng: &Engagement) -> Result<(), GateError> {
    if !eng.written_auth {
        return Err(GateError::MissingWrittenAuth);
    }
    if !eng.roe_accepted {
        return Err(GateError::RoeNotAccepted);
    }
    if eng.systems_in_scope.is_empty() {
        return Err(GateError::EmptyScope);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Engagement {
        Engagement {
            client: "Acme".into(),
            systems_in_scope: vec!["lab.example.test".into()],
            start_date: "2026-01-01".into(),
            end_date: "2026-01-07".into(),
            written_auth: true,
            roe_accepted: true,
        }
    }

    #[test]
    fn green_path_with_roe() {
        assert_eq!(engage_allowed(&base()), Ok(()));
    }

    #[test]
    fn blocks_without_roe() {
        let mut e = base();
        e.roe_accepted = false;
        assert_eq!(engage_allowed(&e), Err(GateError::RoeNotAccepted));
    }

    #[test]
    fn blocks_without_written_auth() {
        let mut e = base();
        e.written_auth = false;
        assert_eq!(engage_allowed(&e), Err(GateError::MissingWrittenAuth));
    }

    #[test]
    fn blocks_empty_scope() {
        let mut e = base();
        e.systems_in_scope.clear();
        assert_eq!(engage_allowed(&e), Err(GateError::EmptyScope));
    }
}

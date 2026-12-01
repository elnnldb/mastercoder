//! Lab 00-01 — Identity vs authentication vs authorization
//!
//! **WHY:** Conflating the three causes both over-trust and over-restriction.
//! **WORKED EXAMPLE:** Classify a control as Identity, Authn, or Authz.
//! **HARD MODE:** Wipe; rebuild Concern + classify from scratch.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Concern {
    Identity,
    Authn,
    Authz,
}

/// Classify a short control description into Identity / Authn / Authz.
pub fn classify(control: &str) -> Option<Concern> {
    let c = control.to_ascii_lowercase();
    if c.contains("who is the subject") || c.contains("principal record") || c.contains("directory entry") {
        Some(Concern::Identity)
    } else if c.contains("password") || c.contains("passkey") || c.contains("prove") || c.contains("mfa factor") {
        Some(Concern::Authn)
    } else if c.contains("permission") || c.contains("role allow") || c.contains("policy decide") || c.contains("scope check") {
        Some(Concern::Authz)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_three_concerns() {
        assert_eq!(classify("principal record in directory"), Some(Concern::Identity));
        assert_eq!(classify("prove possession of passkey"), Some(Concern::Authn));
        assert_eq!(classify("role allow on admin route"), Some(Concern::Authz));
    }

    #[test]
    fn unknown_is_none() {
        assert_eq!(classify("paint the office blue"), None);
    }
}

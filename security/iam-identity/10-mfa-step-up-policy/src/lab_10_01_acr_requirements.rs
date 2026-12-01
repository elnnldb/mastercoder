//! Lab 10-01 — ACR requirement table
//!
//! **WHY:** Actions map to minimum authentication context class (ACR).
//! **WORKED EXAMPLE:** Lookup required ACR; compare session ACR level.
//! **HARD MODE:** Wipe; rebuild AcrLevel + meets.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AcrLevel {
    Aal1 = 1,
    Aal2 = 2,
    Aal3 = 3,
}

pub fn required_acr(action: &str) -> AcrLevel {
    match action {
        "view_profile" => AcrLevel::Aal1,
        "change_email" | "transfer_funds" => AcrLevel::Aal2,
        "export_keys" | "disable_mfa" => AcrLevel::Aal3,
        _ => AcrLevel::Aal2, // fail-closed default for unknown sensitive-ish
    }
}

pub fn meets_acr(session: AcrLevel, required: AcrLevel) -> bool {
    session >= required
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_and_compares() {
        assert_eq!(required_acr("view_profile"), AcrLevel::Aal1);
        assert_eq!(required_acr("transfer_funds"), AcrLevel::Aal2);
        assert_eq!(required_acr("disable_mfa"), AcrLevel::Aal3);
        assert!(meets_acr(AcrLevel::Aal2, AcrLevel::Aal2));
        assert!(!meets_acr(AcrLevel::Aal1, AcrLevel::Aal2));
    }
}

//! Lab 15-02 — Audience restrict
//!
//! **WHY:** Assertions must target this SP/RP; foreign audiences fail closed.
//! **WORKED EXAMPLE:** audience list must contain expected_sp.
//! **HARD MODE:** Wipe; rebuild audience_ok.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

pub fn audience_ok(audiences: &[&str], expected_sp: &str) -> Result<(), &'static str> {
    if expected_sp.trim().is_empty() {
        return Err("empty_expected");
    }
    if audiences.iter().any(|a| *a == expected_sp) {
        Ok(())
    } else {
        Err("audience_mismatch")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_expected_sp() {
        assert!(audience_ok(&["sp-a", "sp-b"], "sp-a").is_ok());
        assert!(audience_ok(&["sp-b"], "sp-a").is_err());
    }
}

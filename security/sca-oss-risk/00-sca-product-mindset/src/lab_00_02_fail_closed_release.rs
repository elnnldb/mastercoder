//! Lab 00-02 — Fail-closed release
//!
//! **WHY:** Soft-fail “ship with findings” is how CRITICAL / denied licenses escape.
//! **WORKED EXAMPLE:** Release only when every gate is true; empty → Deny.
//! **HARD MODE:** Wipe; rebuild ReleaseDecision + release_gate.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseDecision {
    Allow,
    Deny,
}

pub fn release_gate(gates: &[bool]) -> ReleaseDecision {
    if gates.is_empty() {
        return ReleaseDecision::Deny;
    }
    if gates.iter().all(|&ok| ok) {
        ReleaseDecision::Allow
    } else {
        ReleaseDecision::Deny
    }
}

pub fn sca_gates(inventory_ok: bool, policy_ok: bool, ci_ok: bool) -> Vec<bool> {
    vec![inventory_ok, policy_ok, ci_ok]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_or_false_denies() {
        assert_eq!(release_gate(&[]), ReleaseDecision::Deny);
        assert_eq!(release_gate(&[true, false]), ReleaseDecision::Deny);
    }

    #[test]
    fn all_true_allows() {
        let g = sca_gates(true, true, true);
        assert_eq!(release_gate(&g), ReleaseDecision::Allow);
    }
}

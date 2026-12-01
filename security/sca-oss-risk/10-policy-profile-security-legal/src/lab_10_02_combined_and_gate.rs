//! Lab 10-02 — Security AND legal
//!
//! **WHY:** SCA products combine security and legal profiles — both must pass.
//! **WORKED EXAMPLE:** Allow only when security_ok AND legal_ok.
//! **HARD MODE:** Wipe; rebuild combined_gate.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

use crate::lab_10_01_security_gate::Gate;

pub fn combined_gate(security_ok: bool, legal_ok: bool) -> Gate {
    if security_ok && legal_ok {
        Gate::Allow
    } else {
        Gate::Deny
    }
}

pub fn from_pair(sec: Gate, legal: Gate) -> Gate {
    combined_gate(sec == Gate::Allow, legal == Gate::Allow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn and_semantics() {
        assert_eq!(combined_gate(true, true), Gate::Allow);
        assert_eq!(combined_gate(true, false), Gate::Deny);
        assert_eq!(combined_gate(false, true), Gate::Deny);
        assert_eq!(from_pair(Gate::Allow, Gate::Deny), Gate::Deny);
    }
}

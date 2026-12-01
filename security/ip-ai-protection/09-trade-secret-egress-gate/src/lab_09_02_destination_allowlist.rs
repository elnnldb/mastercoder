//! Lab 09-02 — Destination allowlist
//!
//! **WHY:** Even clean payloads should only go to approved AI destinations.
//! **WORKED EXAMPLE:** Allowlist host; deny unknown + secret payloads always.
//! **HARD MODE:** Wipe; rebuild egress_gate.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

use crate::lab_09_01_secret_pattern_detect::has_secrets;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Egress {
    Allow,
    Deny,
}

pub fn egress_gate(payload: &str, destination: &str, allowlist: &[&str]) -> Egress {
    if has_secrets(payload) {
        return Egress::Deny;
    }
    if destination.is_empty() || !allowlist.iter().any(|a| *a == destination) {
        return Egress::Deny;
    }
    Egress::Allow
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_and_secrets() {
        let al = ["corp-llm.example"];
        assert_eq!(egress_gate("hi", "corp-llm.example", &al), Egress::Allow);
        assert_eq!(egress_gate("hi", "shadow.ai", &al), Egress::Deny);
        assert_eq!(
            egress_gate("CONFIDENTIAL: x", "corp-llm.example", &al),
            Egress::Deny
        );
    }
}

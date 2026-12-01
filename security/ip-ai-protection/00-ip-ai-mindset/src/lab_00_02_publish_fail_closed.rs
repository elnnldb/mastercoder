//! Lab 00-02 — Fail-closed publish gates
//!
//! **WHY:** Soft-fail “ship anyway” is how infringing or secret material leaks.
//! **WORKED EXAMPLE:** Publish only when every checklist gate is true; empty → deny.
//! **HARD MODE:** Wipe; rebuild PublishDecision + publish_gate.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishDecision {
    Allow,
    Deny,
}

pub fn publish_gate(checks: &[bool]) -> PublishDecision {
    if checks.is_empty() {
        return PublishDecision::Deny;
    }
    if checks.iter().all(|&ok| ok) {
        PublishDecision::Allow
    } else {
        PublishDecision::Deny
    }
}

pub fn required_checks(license_ok: bool, secrets_ok: bool, attribution_ok: bool) -> Vec<bool> {
    vec![license_ok, secrets_ok, attribution_ok]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_or_any_false_denies() {
        assert_eq!(publish_gate(&[]), PublishDecision::Deny);
        assert_eq!(publish_gate(&[true, false, true]), PublishDecision::Deny);
    }

    #[test]
    fn all_true_allows() {
        let c = required_checks(true, true, true);
        assert_eq!(publish_gate(&c), PublishDecision::Allow);
    }
}

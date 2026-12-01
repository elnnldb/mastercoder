//! Lab 04-02 — Restrictions gate
//!
//! **WHY:** Shipping without stated restrictions hides outbound IP limits.
//! **WORKED EXAMPLE:** Fail-closed gate requiring non-empty restrictions string.
//! **HARD MODE:** Wipe; rebuild restrictions_gate.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

use crate::lab_04_01_intended_use_training::{validate_ip_fields, ModelCardIpFields};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardPublish {
    Allow,
    Deny,
}

pub fn restrictions_gate(c: &ModelCardIpFields) -> CardPublish {
    if validate_ip_fields(c).is_err() {
        return CardPublish::Deny;
    }
    if c.restrictions.trim().is_empty() {
        return CardPublish::Deny;
    }
    CardPublish::Allow
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_restrictions_deny() {
        let c = ModelCardIpFields {
            intended_use: "chat".into(),
            training_summary: "internal".into(),
            restrictions: "  ".into(),
        };
        assert_eq!(restrictions_gate(&c), CardPublish::Deny);
    }

    #[test]
    fn complete_allows() {
        let c = ModelCardIpFields {
            intended_use: "chat".into(),
            training_summary: "internal".into(),
            restrictions: "no weight export".into(),
        };
        assert_eq!(restrictions_gate(&c), CardPublish::Allow);
    }
}

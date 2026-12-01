//! Lab 00-02 — Fail-closed schema
//!
//! **WHY:** Unknown or incomplete schemas must not emit.
//! **WORKED EXAMPLE:** Missing required field → Reject; never best-effort drop.
//! **HARD MODE:** Wipe; rebuild decide/emit gate.
//! **FIDELITY:** Teaching sketch — fail-closed contract only.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaCheck {
    pub required_present: bool,
    pub unknown_fields: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmitDecision {
    Emit,
    Reject,
}

pub fn decide(check: &SchemaCheck) -> EmitDecision {
    if check.required_present && !check.unknown_fields {
        EmitDecision::Emit
    } else {
        EmitDecision::Reject
    }
}

pub fn fail_closed(required_ok: bool, unknown: bool) -> bool {
    decide(&SchemaCheck {
        required_present: required_ok,
        unknown_fields: unknown,
    }) == EmitDecision::Reject
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_emits() {
        assert_eq!(
            decide(&SchemaCheck {
                required_present: true,
                unknown_fields: false
            }),
            EmitDecision::Emit
        );
    }

    #[test]
    fn missing_required_rejects() {
        assert_eq!(
            decide(&SchemaCheck {
                required_present: false,
                unknown_fields: false
            }),
            EmitDecision::Reject
        );
        assert!(fail_closed(false, false));
    }

    #[test]
    fn unknown_fields_reject() {
        assert_eq!(
            decide(&SchemaCheck {
                required_present: true,
                unknown_fields: true
            }),
            EmitDecision::Reject
        );
    }
}

//! Lab 00-02 — Fail-closed gateway defaults
//!
//! **WHY:** Ambiguous auth/route/policy must deny, not allow.
//! **WORKED EXAMPLE:** Default-deny decision helpers.
//! **HARD MODE:** Wipe; rebuild fail-closed gates.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Deny,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateInputs {
    pub route_matched: bool,
    pub authn_ok: Option<bool>,
    pub authz_ok: Option<bool>,
}

/// Fail-closed: missing match or missing/false authn/authz ⇒ Deny.
pub fn decide(i: GateInputs) -> Decision {
    if !i.route_matched {
        return Decision::Deny;
    }
    match (i.authn_ok, i.authz_ok) {
        (Some(true), Some(true)) => Decision::Allow,
        _ => Decision::Deny,
    }
}

pub fn default_policy_on_parse_error() -> Decision {
    Decision::Deny
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allow_only_when_fully_ok() {
        assert_eq!(
            decide(GateInputs {
                route_matched: true,
                authn_ok: Some(true),
                authz_ok: Some(true),
            }),
            Decision::Allow
        );
    }

    #[test]
    fn deny_on_missing_authz() {
        assert_eq!(
            decide(GateInputs {
                route_matched: true,
                authn_ok: Some(true),
                authz_ok: None,
            }),
            Decision::Deny
        );
    }

    #[test]
    fn deny_unmatched_and_parse_error() {
        assert_eq!(
            decide(GateInputs {
                route_matched: false,
                authn_ok: Some(true),
                authz_ok: Some(true),
            }),
            Decision::Deny
        );
        assert_eq!(default_policy_on_parse_error(), Decision::Deny);
    }
}

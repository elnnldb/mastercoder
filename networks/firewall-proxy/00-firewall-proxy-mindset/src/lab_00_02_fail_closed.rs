//! Lab 00-02 — Fail-closed default-deny gate
//!
//! **WHY:** Ambiguous policy must deny, not allow.
//! **WORKED EXAMPLE:** Gate requires explicit allow + validated config.
//! **HARD MODE:** Wipe; rebuild `validate_fail_closed`.
//! DEFENSIVE / AUTHORIZED LAB ONLY — no bypass.

#[derive(Debug, Clone)]
pub struct PolicyConfig {
    pub rules_loaded: bool,
    pub default_action: Action,
    pub explicit_allows: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Allow,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateError {
    RulesNotLoaded,
    DefaultNotDeny,
}

/// Fail closed: rules must be loaded AND default must be Deny.
pub fn validate_fail_closed(cfg: &PolicyConfig) -> Result<(), GateError> {
    if !cfg.rules_loaded {
        return Err(GateError::RulesNotLoaded);
    }
    if cfg.default_action != Action::Deny {
        return Err(GateError::DefaultNotDeny);
    }
    Ok(())
}

pub fn decide_unmatched(cfg: &PolicyConfig) -> Action {
    let _ = validate_fail_closed(cfg);
    Action::Deny
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_loaded_default_deny() {
        let cfg = PolicyConfig {
            rules_loaded: true,
            default_action: Action::Deny,
            explicit_allows: 3,
        };
        assert_eq!(validate_fail_closed(&cfg), Ok(()));
        assert_eq!(decide_unmatched(&cfg), Action::Deny);
    }

    #[test]
    fn rejects_default_allow() {
        let cfg = PolicyConfig {
            rules_loaded: true,
            default_action: Action::Allow,
            explicit_allows: 1,
        };
        assert_eq!(validate_fail_closed(&cfg), Err(GateError::DefaultNotDeny));
    }

    #[test]
    fn rejects_unloaded_rules() {
        let cfg = PolicyConfig {
            rules_loaded: false,
            default_action: Action::Deny,
            explicit_allows: 0,
        };
        assert_eq!(validate_fail_closed(&cfg), Err(GateError::RulesNotLoaded));
        assert_eq!(decide_unmatched(&cfg), Action::Deny);
    }
}

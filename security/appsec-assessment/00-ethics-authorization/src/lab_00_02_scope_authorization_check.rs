//! Lab 00-02 — Scope authorization check
//!
//! **WHY:** Every target must be checked against the authorized scope list before review.
//! **WORKED EXAMPLE:** exact hostname match against systems_in_scope.
//! **HARD MODE:** Wipe; rebuild exact-match scope gate.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use super::lab_00_01_roe_gate::{assess_allowed, Engagement, GateError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopeError {
    Gate(GateError),
    OutOfScope(String),
}

/// Returns Ok if engagement is authorized AND target is exactly listed in scope.
pub fn target_authorized(eng: &Engagement, target: &str) -> Result<(), ScopeError> {
    assess_allowed(eng).map_err(ScopeError::Gate)?;
    if eng.systems_in_scope.iter().any(|s| s == target) {
        Ok(())
    } else {
        Err(ScopeError::OutOfScope(target.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eng() -> Engagement {
        Engagement {
            client: "Acme".into(),
            systems_in_scope: vec!["api.example.test".into(), "app.example.test".into()],
            start_date: "2026-01-01".into(),
            end_date: "2026-01-07".into(),
            written_auth: true,
            roe_accepted: true,
        }
    }

    #[test]
    fn in_scope_ok() {
        assert_eq!(target_authorized(&eng(), "api.example.test"), Ok(()));
    }

    #[test]
    fn out_of_scope_blocked() {
        assert_eq!(
            target_authorized(&eng(), "evil.example.test"),
            Err(ScopeError::OutOfScope("evil.example.test".into()))
        );
    }

    #[test]
    fn gate_still_required() {
        let mut e = eng();
        e.roe_accepted = false;
        assert!(matches!(
            target_authorized(&e, "api.example.test"),
            Err(ScopeError::Gate(_))
        ));
    }
}

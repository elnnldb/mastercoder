//! Lab 00-02 — Scope allowlist + fail-closed
//!
//! **WHY:** Ambiguous or unauthorized scope must deny inspection.
//! **WORKED EXAMPLE:** Target must match allowlisted CIDR-like prefixes (string).
//! **HARD MODE:** Wipe; rebuild `scope_permits`.
//! AUTHORIZED LAB / NETWORK DEFENSE ONLY — fail closed.

#[derive(Debug, Clone)]
pub struct ScopePolicy {
    pub auth_ok: bool,
    pub allowed_prefixes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeDecision {
    Allow,
    Deny,
}

/// Fail closed: no auth → Deny; unmatched target → Deny.
pub fn scope_permits(policy: &ScopePolicy, target: &str) -> ScopeDecision {
    if !policy.auth_ok {
        return ScopeDecision::Deny;
    }
    if policy
        .allowed_prefixes
        .iter()
        .any(|p| target == p || target.starts_with(p.trim_end_matches('/')))
    {
        return ScopeDecision::Allow;
    }
    // Also allow exact prefix string equality for lab fixtures like "10.0.0.0/8".
    if policy.allowed_prefixes.iter().any(|p| p == target) {
        return ScopeDecision::Allow;
    }
    ScopeDecision::Deny
}

pub fn inspect_allowed(policy: &ScopePolicy, target: &str) -> bool {
    scope_permits(policy, target) == ScopeDecision::Allow
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deny_without_auth() {
        let p = ScopePolicy {
            auth_ok: false,
            allowed_prefixes: vec!["10.0.0.0/8".into()],
        };
        assert_eq!(scope_permits(&p, "10.0.0.0/8"), ScopeDecision::Deny);
        assert!(!inspect_allowed(&p, "10.0.0.0/8"));
    }

    #[test]
    fn allow_listed_target() {
        let p = ScopePolicy {
            auth_ok: true,
            allowed_prefixes: vec!["10.0.0.0/8".into(), "lab.example".into()],
        };
        assert_eq!(scope_permits(&p, "10.0.0.0/8"), ScopeDecision::Allow);
        assert_eq!(scope_permits(&p, "lab.example"), ScopeDecision::Allow);
        assert_eq!(scope_permits(&p, "8.8.8.8"), ScopeDecision::Deny);
    }
}

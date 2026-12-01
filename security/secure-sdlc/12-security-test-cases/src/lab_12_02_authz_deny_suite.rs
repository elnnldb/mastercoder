//! Lab 12-02 — Authz deny suite
//!
//! **WHY:** Authz negative tests prove deny-by-default for foreign tenants/roles.
//! **WORKED EXAMPLE:** viewer+delete → Deny; admin+read own → Allow.
//! **HARD MODE:** Rebuild Decision engine from matrix.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Deny,
}

#[derive(Debug, Clone)]
pub struct AuthzCase {
    pub role: &'static str,
    pub action: &'static str,
    pub tenant_match: bool,
    pub expect: Decision,
}

pub fn decide(role: &str, action: &str, tenant_match: bool) -> Decision {
    if !tenant_match {
        return Decision::Deny;
    }
    match (role, action) {
        ("admin", _) => Decision::Allow,
        ("editor", "read" | "write") => Decision::Allow,
        ("viewer", "read") => Decision::Allow,
        _ => Decision::Deny,
    }
}

pub fn suite() -> Vec<AuthzCase> {
    vec![
        AuthzCase {
            role: "viewer",
            action: "delete",
            tenant_match: true,
            expect: Decision::Deny,
        },
        AuthzCase {
            role: "editor",
            action: "read",
            tenant_match: false,
            expect: Decision::Deny,
        },
        AuthzCase {
            role: "admin",
            action: "manage",
            tenant_match: true,
            expect: Decision::Allow,
        },
        AuthzCase {
            role: "viewer",
            action: "read",
            tenant_match: true,
            expect: Decision::Allow,
        },
    ]
}

pub fn failures(cases: &[AuthzCase]) -> usize {
    cases
        .iter()
        .filter(|c| decide(c.role, c.action, c.tenant_match) != c.expect)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suite_holds() {
        assert_eq!(failures(&suite()), 0);
    }

    #[test]
    fn cross_tenant_denied() {
        assert_eq!(decide("admin", "read", false), Decision::Deny);
    }
}

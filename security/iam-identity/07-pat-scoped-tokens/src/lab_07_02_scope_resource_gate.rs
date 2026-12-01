//! Lab 07-02 — Scope ∩ resource gate
//!
//! **WHY:** Holding a scope is not enough — resource policy must intersect.
//! **WORKED EXAMPLE:** Allow iff token scopes contain required scope for resource.
//! **HARD MODE:** Wipe; rebuild gate_access.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourcePolicy {
    pub resource: String,
    pub required_scope: String,
}

pub fn gate_access(
    token_scopes: &[&str],
    policy: &ResourcePolicy,
    resource: &str,
) -> Result<(), &'static str> {
    if policy.resource != resource {
        return Err("resource_mismatch");
    }
    if token_scopes.iter().any(|s| *s == policy.required_scope) {
        Ok(())
    } else {
        Err("insufficient_scope")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersects_scope_and_resource() {
        let p = ResourcePolicy {
            resource: "repo/acme".into(),
            required_scope: "repo:read".into(),
        };
        assert!(gate_access(&["repo:read", "gist"], &p, "repo/acme").is_ok());
        assert!(gate_access(&["gist"], &p, "repo/acme").is_err());
        assert!(gate_access(&["repo:read"], &p, "repo/other").is_err());
    }
}

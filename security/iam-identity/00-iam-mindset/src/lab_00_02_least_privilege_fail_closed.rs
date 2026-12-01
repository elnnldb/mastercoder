//! Lab 00-02 — Least privilege + fail-closed
//!
//! **WHY:** Default-allow and soft-fail are how over-privileged access sticks.
//! **WORKED EXAMPLE:** Grant only requested scopes that intersect policy; empty/unknown → deny.
//! **HARD MODE:** Wipe; rebuild Decision from RequestedScopes alone.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Deny,
}

pub fn least_privilege_grant(requested: &[&str], allowed_by_policy: &[&str]) -> Vec<String> {
    requested
        .iter()
        .filter(|s| allowed_by_policy.contains(s))
        .map(|s| (*s).to_string())
        .collect()
}

pub fn fail_closed_decide(checks_ok: &[bool]) -> Decision {
    if checks_ok.is_empty() {
        return Decision::Deny;
    }
    if checks_ok.iter().all(|&ok| ok) {
        Decision::Allow
    } else {
        Decision::Deny
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersects_only() {
        let g = least_privilege_grant(&["read", "admin"], &["read", "write"]);
        assert_eq!(g, vec!["read".to_string()]);
    }

    #[test]
    fn empty_or_fail_denies() {
        assert_eq!(fail_closed_decide(&[]), Decision::Deny);
        assert_eq!(fail_closed_decide(&[true, false]), Decision::Deny);
        assert_eq!(fail_closed_decide(&[true, true]), Decision::Allow);
    }
}

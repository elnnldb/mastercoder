//! Lab 07-01 — Scope set model
//!
//! **WHY:** PATs are least-privilege only if scopes are explicit sets.
//! **WORKED EXAMPLE:** Parse space-delimited scopes; has_all / has_any.
//! **HARD MODE:** Wipe; rebuild ScopeSet.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeSet {
    pub scopes: Vec<String>,
}

pub fn parse_scopes(raw: &str) -> ScopeSet {
    let scopes = raw
        .split_whitespace()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();
    ScopeSet { scopes }
}

impl ScopeSet {
    pub fn has_all(&self, need: &[&str]) -> bool {
        need.iter().all(|n| self.scopes.iter().any(|s| s == n))
    }

    pub fn has_any(&self, need: &[&str]) -> bool {
        need.iter().any(|n| self.scopes.iter().any(|s| s == n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_checks() {
        let s = parse_scopes("repo:read gist:write");
        assert!(s.has_all(&["repo:read"]));
        assert!(!s.has_all(&["repo:read", "admin"]));
        assert!(s.has_any(&["admin", "gist:write"]));
    }
}

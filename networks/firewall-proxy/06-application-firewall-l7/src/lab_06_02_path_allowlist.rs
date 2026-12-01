//! Lab 06-02 — HTTP path allowlist
//!
//! **WHY:** Restrict which URL paths may pass the app firewall.
//! **WORKED EXAMPLE:** Prefix/exact path allowlist.
//! **HARD MODE:** Wipe; rebuild `path_allowed`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone)]
pub struct PathPolicy {
    pub exact: Vec<String>,
    pub prefixes: Vec<String>,
}

pub fn path_allowed(policy: &PathPolicy, path: &str) -> bool {
    if policy.exact.iter().any(|p| p == path) {
        return true;
    }
    policy.prefixes.iter().any(|pref| path.starts_with(pref))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_and_prefix() {
        let p = PathPolicy {
            exact: vec!["/health".into()],
            prefixes: vec!["/api/v1/".into()],
        };
        assert!(path_allowed(&p, "/health"));
        assert!(path_allowed(&p, "/api/v1/users"));
        assert!(!path_allowed(&p, "/admin"));
    }
}

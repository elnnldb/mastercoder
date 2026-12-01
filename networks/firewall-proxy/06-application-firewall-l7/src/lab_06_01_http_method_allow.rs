//! Lab 06-01 — HTTP method allowlist
//!
//! **WHY:** L7 firewalls constrain verbs (GET/POST/…).
//! **WORKED EXAMPLE:** Allow only listed methods.
//! **HARD MODE:** Wipe; rebuild `method_allowed`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodPolicy {
    pub allowed: Vec<String>,
}

pub fn method_allowed(policy: &MethodPolicy, method: &str) -> bool {
    policy
        .allowed
        .iter()
        .any(|m| m.eq_ignore_ascii_case(method))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_get_post() {
        let p = MethodPolicy {
            allowed: vec!["GET".into(), "POST".into()],
        };
        assert!(method_allowed(&p, "GET"));
        assert!(method_allowed(&p, "post"));
        assert!(!method_allowed(&p, "DELETE"));
    }
}

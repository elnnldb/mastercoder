//! Lab 09-01 — SNI allowlist policy data
//!
//! **WHY:** TLS terminate policy often gates by Server Name Indication.
//! **WORKED EXAMPLE:** Allowlist check on SNI string (policy data only).
//! **HARD MODE:** Wipe; rebuild `sni_allowed`.
//! DEFENSIVE / AUTHORIZED LAB ONLY — no crypto implementation.

#[derive(Debug, Clone)]
pub struct SniPolicy {
    pub allowed_names: Vec<String>,
}

pub fn sni_allowed(policy: &SniPolicy, sni: &str) -> bool {
    policy
        .allowed_names
        .iter()
        .any(|n| n.eq_ignore_ascii_case(sni))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist() {
        let p = SniPolicy {
            allowed_names: vec!["app.example.com".into(), "api.example.com".into()],
        };
        assert!(sni_allowed(&p, "APP.example.com"));
        assert!(!sni_allowed(&p, "evil.example.com"));
    }
}

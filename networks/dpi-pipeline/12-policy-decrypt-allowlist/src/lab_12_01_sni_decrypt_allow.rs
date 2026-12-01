//! Lab 12-01 — SNI decrypt allowlist
//!
//! **WHY:** Terminate/decrypt is a policy decision, not a default.
//! **WORKED EXAMPLE:** SNI must appear on decrypt allowlist.
//! **HARD MODE:** Wipe; rebuild `sni_decrypt_permitted`.
//! AUTHORIZED LAB ONLY — fail closed.

#[derive(Debug, Clone)]
pub struct DecryptSniPolicy {
    pub allowed_sni: Vec<String>,
}

pub fn sni_decrypt_permitted(policy: &DecryptSniPolicy, sni: &str) -> bool {
    policy
        .allowed_sni
        .iter()
        .any(|a| a.eq_ignore_ascii_case(sni))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist() {
        let p = DecryptSniPolicy {
            allowed_sni: vec!["app.lab.local".into()],
        };
        assert!(sni_decrypt_permitted(&p, "APP.lab.local"));
        assert!(!sni_decrypt_permitted(&p, "evil.example"));
    }
}

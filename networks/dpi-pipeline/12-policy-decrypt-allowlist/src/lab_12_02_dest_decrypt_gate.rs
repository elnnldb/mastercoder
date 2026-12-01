//! Lab 12-02 — Dest + SNI combined gate
//!
//! **WHY:** Both destination and SNI should permit decrypt (fail-closed).
//! **WORKED EXAMPLE:** Combined gate requires both allowlists.
//! **HARD MODE:** Wipe; rebuild `decrypt_permitted`.
//! AUTHORIZED LAB ONLY.

use crate::lab_12_01_sni_decrypt_allow::{sni_decrypt_permitted, DecryptSniPolicy};

#[derive(Debug, Clone)]
pub struct DecryptDestPolicy {
    pub allowed_dests: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecryptDecision {
    Permitted,
    Denied,
}

pub fn decrypt_permitted(
    sni_pol: &DecryptSniPolicy,
    dest_pol: &DecryptDestPolicy,
    sni: &str,
    dest: &str,
) -> DecryptDecision {
    let sni_ok = sni_decrypt_permitted(sni_pol, sni);
    let dest_ok = dest_pol.allowed_dests.iter().any(|d| d == dest);
    if sni_ok && dest_ok {
        DecryptDecision::Permitted
    } else {
        DecryptDecision::Denied
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_required() {
        let sni = DecryptSniPolicy {
            allowed_sni: vec!["app.lab.local".into()],
        };
        let dest = DecryptDestPolicy {
            allowed_dests: vec!["10.0.0.5".into()],
        };
        assert_eq!(
            decrypt_permitted(&sni, &dest, "app.lab.local", "10.0.0.5"),
            DecryptDecision::Permitted
        );
        assert_eq!(
            decrypt_permitted(&sni, &dest, "app.lab.local", "1.2.3.4"),
            DecryptDecision::Denied
        );
        assert_eq!(
            decrypt_permitted(&sni, &dest, "other", "10.0.0.5"),
            DecryptDecision::Denied
        );
    }
}

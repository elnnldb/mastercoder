//! Lab 05-01 — Deny-list check
//!
//! **WHY:** Legal policy often hard-denies specific SPDX ids for outbound products.
//! **WORKED EXAMPLE:** Id on deny list → Deny; else Allow (unknown stays reviewable).
//! **HARD MODE:** Wipe; rebuild Policy + check_deny_list.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    Allow,
    Deny,
}

pub fn check_deny_list(spdx: &str, deny: &[&str]) -> Policy {
    let id = spdx.trim();
    if id.is_empty() || id == "NOASSERTION" {
        return Policy::Deny; // fail-closed on unknown
    }
    if deny.iter().any(|d| *d == id) {
        Policy::Deny
    } else {
        Policy::Allow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denies_listed_and_unknown() {
        let deny = ["GPL-3.0-only", "AGPL-3.0-only"];
        assert_eq!(check_deny_list("GPL-3.0-only", &deny), Policy::Deny);
        assert_eq!(check_deny_list("NOASSERTION", &deny), Policy::Deny);
        assert_eq!(check_deny_list("MIT", &deny), Policy::Allow);
    }
}

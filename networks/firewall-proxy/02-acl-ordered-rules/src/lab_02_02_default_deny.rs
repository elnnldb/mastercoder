//! Lab 02-02 — Default deny when no rule matches
//!
//! **WHY:** Unmatched traffic must be denied.
//! **WORKED EXAMPLE:** Wrap first-match with default Deny.
//! **HARD MODE:** Wipe; rebuild `decide`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

use crate::lab_02_01_first_match::{evaluate_first_match, Rule, Verdict};

pub fn decide(rules: &[Rule], dst_port: u16) -> (Verdict, Option<String>) {
    match evaluate_first_match(rules, dst_port) {
        Some(r) => (r.verdict, Some(r.id.clone())),
        None => (Verdict::Deny, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allow_when_matched() {
        let rules = [Rule {
            id: "web".into(),
            match_dst_port: 443,
            verdict: Verdict::Allow,
        }];
        let (v, id) = decide(&rules, 443);
        assert_eq!(v, Verdict::Allow);
        assert_eq!(id.as_deref(), Some("web"));
    }

    #[test]
    fn default_deny() {
        let rules = [Rule {
            id: "web".into(),
            match_dst_port: 443,
            verdict: Verdict::Allow,
        }];
        let (v, id) = decide(&rules, 23);
        assert_eq!(v, Verdict::Deny);
        assert!(id.is_none());
    }
}

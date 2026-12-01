//! Lab 16-02 — Emergency distrust gate
//!
//! **WHY:** Compromised roots must be distrustable immediately.
//! **WORKED EXAMPLE:** Distrusted set overrides otherwise-valid pin.
//! **HARD MODE:** Wipe; rebuild is_trusted alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustDecision {
    pub root_id: String,
}

pub fn is_trusted(root_id: &str, distrust: &BTreeSet<String>) -> bool {
    !distrust.contains(root_id)
}

pub fn emergency_distrust(set: &mut BTreeSet<String>, root_id: &str) {
    set.insert(root_id.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distrust_blocks() {
        let mut d = BTreeSet::new();
        assert!(is_trusted("root-a", &d));
        emergency_distrust(&mut d, "root-a");
        assert!(!is_trusted("root-a", &d));
        assert!(is_trusted("root-b", &d));
    }
}

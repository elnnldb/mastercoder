//! Lab 16-02 — Release blocked without checklist
//!
//! **WHY:** Incomplete IP review must fail-closed block release.
//! **WORKED EXAMPLE:** Ship only when missing_items is empty.
//! **HARD MODE:** Wipe; rebuild ReleaseDecision + release_gate.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

use crate::lab_16_01_ip_checklist_items::missing_items;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseDecision {
    Ship,
    Block,
}

pub fn release_gate(completed: &[&str]) -> ReleaseDecision {
    if missing_items(completed).is_empty() {
        ReleaseDecision::Ship
    } else {
        ReleaseDecision::Block
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_16_01_ip_checklist_items::required_items;

    #[test]
    fn blocks_incomplete() {
        assert_eq!(release_gate(&["license_compat"]), ReleaseDecision::Block);
        assert_eq!(release_gate(&required_items()[..]), ReleaseDecision::Ship);
    }
}

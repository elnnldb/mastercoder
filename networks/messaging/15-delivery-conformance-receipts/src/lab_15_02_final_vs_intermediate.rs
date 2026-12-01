//! Lab 15-02 — Final vs intermediate receipt states
//!
//! **WHY:** Conformance tests must know when a message lifecycle is closed.
//! **WORKED EXAMPLE:** Finality predicate + transition allow-list.
//! **HARD MODE:** Wipe; rebuild.

use crate::lab_15_01_receipt_status_matrix::{outcome_for_stat, Outcome};

pub fn is_final(stat: &str) -> bool {
    matches!(
        outcome_for_stat(stat),
        Outcome::Success | Outcome::Failure
    )
}

pub fn can_transition(from: &str, to: &str) -> bool {
    if is_final(from) {
        return false;
    }
    match (from, to) {
        ("ACCEPTD", "ENROUTE") => true,
        ("ACCEPTD", "DELIVRD") => true,
        ("ACCEPTD", "UNDELIV") | ("ACCEPTD", "REJECTD") | ("ACCEPTD", "EXPIRED") => true,
        ("ENROUTE", "DELIVRD") | ("ENROUTE", "UNDELIV") | ("ENROUTE", "EXPIRED") => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_blocks_further_transition() {
        assert!(is_final("DELIVRD"));
        assert!(!can_transition("DELIVRD", "ENROUTE"));
        assert!(can_transition("ENROUTE", "DELIVRD"));
        assert!(!is_final("ACCEPTD"));
    }
}

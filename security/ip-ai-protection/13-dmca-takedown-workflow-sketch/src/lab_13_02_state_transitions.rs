//! Lab 13-02 — State transitions validate
//!
//! **WHY:** Illegal jumps (Received→Remove without preserve) break custody.
//! **WORKED EXAMPLE:** Allowed transition table; reject others fail-closed.
//! **HARD MODE:** Wipe; rebuild can_transition.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.
//! FIDELITY: teaching state machine — not a takedown automation product.

use crate::lab_13_01_takedown_states::NoticeState;

pub fn can_transition(from: NoticeState, to: NoticeState) -> bool {
    use NoticeState::*;
    matches!(
        (from, to),
        (Received, Preserve)
            | (Preserve, UnderReview)
            | (UnderReview, Remove)
            | (UnderReview, Restore)
            | (Remove, Restore)
    )
}

pub fn apply(from: NoticeState, to: NoticeState) -> Result<NoticeState, NoticeState> {
    if can_transition(from, to) {
        Ok(to)
    } else {
        Err(from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legal_path() {
        assert!(can_transition(NoticeState::Received, NoticeState::Preserve));
        assert!(can_transition(NoticeState::Preserve, NoticeState::UnderReview));
        assert!(can_transition(NoticeState::UnderReview, NoticeState::Remove));
    }

    #[test]
    fn skips_denied() {
        assert!(!can_transition(NoticeState::Received, NoticeState::Remove));
        assert_eq!(
            apply(NoticeState::Received, NoticeState::Remove),
            Err(NoticeState::Received)
        );
    }
}

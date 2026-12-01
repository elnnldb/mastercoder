//! Lab 13-01 — Notice → preserve → remove states
//!
//! **WHY:** DMCA-like workflows need explicit preserve-then-remove states.
//! **WORKED EXAMPLE:** Enum NoticeState: Received, Preserve, Remove, Restore.
//! **HARD MODE:** Wipe; rebuild NoticeState + initial_state.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.
//! FIDELITY: workflow sketch — not legal advice or automated filing kit.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeState {
    Received,
    Preserve,
    UnderReview,
    Remove,
    Restore,
}

pub fn initial_state() -> NoticeState {
    NoticeState::Received
}

pub fn after_preserve(s: NoticeState) -> Option<NoticeState> {
    match s {
        NoticeState::Received => Some(NoticeState::Preserve),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_received_then_preserve() {
        assert_eq!(initial_state(), NoticeState::Received);
        assert_eq!(
            after_preserve(NoticeState::Received),
            Some(NoticeState::Preserve)
        );
        assert!(after_preserve(NoticeState::Remove).is_none());
    }
}

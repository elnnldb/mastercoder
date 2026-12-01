//! Lab 06-02 — terminal states are immutable
//!
//! **WHY:** Captured and Void are terminal. Any further event must fail so
//! ops cannot "uncapture" money in the intent layer (refunds are a separate
//! flow).
//! **WORKED EXAMPLE:** After Capture, Authorize/Capture/Void all error.
//! `is_terminal` true for Captured and Void only.
//! **HARD MODE:** Wipe; rebuild `assert_not_terminal` guards.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermState {
    Created,
    Authorized,
    Captured,
    Void,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermEvent {
    Authorize,
    Capture,
    Void,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TermErr {
    AlreadyTerminal(TermState),
    Illegal { from: TermState, event: TermEvent },
}

pub fn is_terminal(s: TermState) -> bool {
    matches!(s, TermState::Captured | TermState::Void)
}

pub fn apply(state: TermState, event: TermEvent) -> Result<TermState, TermErr> {
    if is_terminal(state) {
        return Err(TermErr::AlreadyTerminal(state));
    }
    match (state, event) {
        (TermState::Created, TermEvent::Authorize) => Ok(TermState::Authorized),
        (TermState::Created, TermEvent::Void) => Ok(TermState::Void),
        (TermState::Authorized, TermEvent::Capture) => Ok(TermState::Captured),
        (TermState::Authorized, TermEvent::Void) => Ok(TermState::Void),
        (from, event) => Err(TermErr::Illegal { from, event }),
    }
}

/// Drive a sequence; stop on first error (state left at last success).
pub fn apply_all(mut state: TermState, events: &[TermEvent]) -> Result<TermState, TermErr> {
    for &e in events {
        state = apply(state, e)?;
    }
    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_rejects_further_events() {
        assert!(is_terminal(TermState::Captured));
        assert!(is_terminal(TermState::Void));
        assert!(!is_terminal(TermState::Authorized));
        for e in [TermEvent::Authorize, TermEvent::Capture, TermEvent::Void] {
            assert!(matches!(
                apply(TermState::Captured, e),
                Err(TermErr::AlreadyTerminal(TermState::Captured))
            ));
            assert!(matches!(
                apply(TermState::Void, e),
                Err(TermErr::AlreadyTerminal(TermState::Void))
            ));
        }
    }

    #[test]
    fn sequence_to_void_then_blocked() {
        let s = apply_all(
            TermState::Created,
            &[TermEvent::Authorize, TermEvent::Void],
        )
        .unwrap();
        assert_eq!(s, TermState::Void);
        assert!(apply(s, TermEvent::Capture).is_err());
    }

    #[test]
    fn illegal_non_terminal_edge() {
        assert!(matches!(
            apply(TermState::Created, TermEvent::Capture),
            Err(TermErr::Illegal { .. })
        ));
    }
}

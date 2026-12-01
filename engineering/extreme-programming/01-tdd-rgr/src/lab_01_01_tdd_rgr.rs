//! Lab 01-01 — TDD state machine
//!
//! **WHY:** Refactor before green violates TDD.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TddState { Red, Green, Refactor }

pub fn advance(state: TddState, tests_pass: bool) -> Option<TddState> {
    match (state, tests_pass) {
        (TddState::Red, false) => Some(TddState::Red),
        (TddState::Red, true) => Some(TddState::Green),
        (TddState::Green, true) => Some(TddState::Refactor),
        (TddState::Green, false) => Some(TddState::Red),
        (TddState::Refactor, true) => Some(TddState::Red),
        (TddState::Refactor, false) => Some(TddState::Green),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_to_green() {
        assert_eq!(advance(TddState::Red, true), Some(TddState::Green));
    }

    #[test]
    fn green_fail_back_red() {
        assert_eq!(advance(TddState::Green, false), Some(TddState::Red));
    }
}

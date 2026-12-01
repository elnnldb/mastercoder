//! Lab 01-02 — May refactor
//!
//! **WHY:** Refactor only when green.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


use crate::lab_01_01_tdd_rgr::TddState;

pub fn may_refactor(state: TddState, tests_pass: bool) -> bool {
    state == TddState::Green && tests_pass
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_01_01_tdd_rgr::TddState;

    #[test]
    fn allowed() {
        assert!(may_refactor(TddState::Green, true));
    }

    #[test]
    fn denied() {
        assert!(!may_refactor(TddState::Red, true));
        assert!(!may_refactor(TddState::Green, false));
    }
}

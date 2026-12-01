//! Lab 06-02 — Pressed / just-pressed
//!
//! **WHY:** Distinguish held vs edge-triggered input.
//! **WORKED EXAMPLE:** Track previous+current bitsets.
//! **HARD MODE:** Wipe; rebuild edge detection.

use crate::lab_06_01_raw_to_action::Action;
use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct ActionState {
    current: HashSet<Action>,
    previous: HashSet<Action>,
}

impl ActionState {
    pub fn begin_frame(&mut self) {
        self.previous = self.current.clone();
        self.current.clear();
    }

    pub fn set_pressed(&mut self, a: Action) {
        self.current.insert(a);
    }

    pub fn pressed(&self, a: Action) -> bool {
        self.current.contains(&a)
    }

    pub fn just_pressed(&self, a: Action) -> bool {
        self.current.contains(&a) && !self.previous.contains(&a)
    }

    pub fn just_released(&self, a: Action) -> bool {
        !self.current.contains(&a) && self.previous.contains(&a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_vs_held() {
        let mut s = ActionState::default();
        s.begin_frame();
        s.set_pressed(Action::Jump);
        assert!(s.pressed(Action::Jump));
        assert!(s.just_pressed(Action::Jump));
        s.begin_frame();
        s.set_pressed(Action::Jump);
        assert!(s.pressed(Action::Jump));
        assert!(!s.just_pressed(Action::Jump));
        s.begin_frame();
        assert!(s.just_released(Action::Jump));
    }
}

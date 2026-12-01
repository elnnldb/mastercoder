//! Lab 14-02 — Selector node
//!
//! **WHY:** Selector succeeds on first child success (fallback).
//! **WORKED EXAMPLE:** Try children until one succeeds.
//! **HARD MODE:** Wipe; rebuild Selector.

use crate::lab_14_01_sequence::{Leaf, Node, Status};

pub struct Selector {
    pub children: Vec<Box<dyn Node>>,
    index: usize,
}

impl Selector {
    pub fn new(children: Vec<Box<dyn Node>>) -> Self {
        Self { children, index: 0 }
    }
}

impl Node for Selector {
    fn tick(&mut self) -> Status {
        while self.index < self.children.len() {
            match self.children[self.index].tick() {
                Status::Success => {
                    self.index = 0;
                    return Status::Success;
                }
                Status::Failure => self.index += 1,
                Status::Running => return Status::Running,
            }
        }
        self.index = 0;
        Status::Failure
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selector_picks_first_success() {
        let mut sel = Selector::new(vec![
            Box::new(Leaf(Status::Failure)),
            Box::new(Leaf(Status::Success)),
            Box::new(Leaf(Status::Failure)),
        ]);
        assert_eq!(sel.tick(), Status::Success);
    }

    #[test]
    fn selector_all_fail() {
        let mut sel = Selector::new(vec![
            Box::new(Leaf(Status::Failure)),
            Box::new(Leaf(Status::Failure)),
        ]);
        assert_eq!(sel.tick(), Status::Failure);
    }
}

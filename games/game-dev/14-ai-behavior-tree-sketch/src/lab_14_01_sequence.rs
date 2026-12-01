//! Lab 14-01 — Sequence node
//!
//! **WHY:** Behavior-tree Sequence succeeds only if all children succeed.
//! **WORKED EXAMPLE:** Tick children in order; fail fast.
//! **HARD MODE:** Wipe; rebuild Sequence.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Success,
    Failure,
    Running,
}

pub trait Node {
    fn tick(&mut self) -> Status;
}

pub struct Sequence {
    pub children: Vec<Box<dyn Node>>,
    index: usize,
}

impl Sequence {
    pub fn new(children: Vec<Box<dyn Node>>) -> Self {
        Self { children, index: 0 }
    }
}

impl Node for Sequence {
    fn tick(&mut self) -> Status {
        while self.index < self.children.len() {
            match self.children[self.index].tick() {
                Status::Success => self.index += 1,
                Status::Failure => {
                    self.index = 0;
                    return Status::Failure;
                }
                Status::Running => return Status::Running,
            }
        }
        self.index = 0;
        Status::Success
    }
}

pub struct Leaf(pub Status);

impl Node for Leaf {
    fn tick(&mut self) -> Status {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequence_all_success() {
        let mut seq = Sequence::new(vec![
            Box::new(Leaf(Status::Success)),
            Box::new(Leaf(Status::Success)),
        ]);
        assert_eq!(seq.tick(), Status::Success);
    }

    #[test]
    fn sequence_fails_fast() {
        let mut seq = Sequence::new(vec![
            Box::new(Leaf(Status::Success)),
            Box::new(Leaf(Status::Failure)),
            Box::new(Leaf(Status::Success)),
        ]);
        assert_eq!(seq.tick(), Status::Failure);
    }
}

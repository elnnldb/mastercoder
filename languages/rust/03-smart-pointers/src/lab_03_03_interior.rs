//! Lab 03-03 — Interior mutability
//!
//! **WHY:** `&self` methods that mutate need interior mutability. `Cell` = `Copy` values, no runtime borrow flag. `RefCell` = runtime borrow checker — `borrow_mut` while borrowed = panic. That panic is a logic bug, same severity as a data race.
//!
//! **WORKED EXAMPLE:** See lab 03-03: `c.get(), 2` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
use std::cell::{Cell, RefCell};

pub struct Counter {
    n: Cell<u32>,
}

impl Counter {
    pub fn new() -> Self {
        Counter { n: Cell::new(0) }
    }
    pub fn inc(&self) {
        self.n.set(self.n.get() + 1);
    }
    pub fn get(&self) -> u32 {
        self.n.get()
    }
}

pub struct Log {
    lines: RefCell<Vec<String>>,
}

impl Log {
    pub fn new() -> Self {
        Log {
            lines: RefCell::new(Vec::new()),
        }
    }
    pub fn push(&self, msg: impl Into<String>) {
        self.lines.borrow_mut().push(msg.into());
    }
    pub fn entries(&self) -> Vec<String> {
        self.lines.borrow().clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_counter() {
        let c = Counter::new();
        c.inc();
        c.inc();
        assert_eq!(c.get(), 2);
    }

    #[test]
    fn refcell_log() {
        let log = Log::new();
        log.push("a");
        log.push("b");
        assert_eq!(log.entries(), vec!["a", "b"]);
    }
}

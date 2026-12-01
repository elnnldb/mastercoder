//! Lab 03-01 — Box & Drop
//!
//! **WHY:** `Box<T>` heap-allocates and owns `T`. Drop order for tuples: fields left-to-right. Cons lists need indirection (`Box`) because otherwise `List` would be infinitely large.
//!
//! **WORKED EXAMPLE:** See lab 03-01: `l.len(), 3` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
use std::cell::RefCell;

thread_local! {
    static DROPPED: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

pub fn take_dropped() -> Vec<&'static str> {
    DROPPED.with(|d| std::mem::take(&mut *d.borrow_mut()))
}

pub struct Probe {
    pub name: &'static str,
}

impl Drop for Probe {
    fn drop(&mut self) {
        DROPPED.with(|d| d.borrow_mut().push(self.name));
    }
}

pub enum List<T> {
    Nil,
    Cons(T, Box<List<T>>),
}

impl<T> List<T> {
    pub fn from_vec(mut xs: Vec<T>) -> Self {
        // Build from the tail so the first element is outermost Cons.
        let mut list = List::Nil;
        for x in xs.into_iter().rev() {
            list = List::Cons(x, Box::new(list));
        }
        list
    }

    pub fn len(&self) -> usize {
        match self {
            List::Nil => 0,
            List::Cons(_, tail) => 1 + tail.len(),
        }
    }
}

pub fn nested_drop_order() -> Vec<&'static str> {
    let _ = take_dropped();
    {
        // Tuple drops field 0 then field 1 → outer then inner.
        let _nested = (
            Probe { name: "outer" },
            Box::new(Probe { name: "inner" }),
        );
    }
    take_dropped()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_len() {
        let l = List::from_vec(vec![1, 2, 3]);
        assert_eq!(l.len(), 3);
    }

    #[test]
    fn drop_order_recorded() {
        let _ = take_dropped();
        let order = nested_drop_order();
        assert_eq!(order, vec!["outer", "inner"]);
    }
}

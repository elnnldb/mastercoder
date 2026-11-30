//! Lab 02-04 — GATs sketch (lending iterator)
//!
//! **WHY:** Classic `Iterator::Item` cannot borrow from `self` — Item must be independent of the iterator's lifetime. GATs (`type Item<'a>`) fix that for overlapping windows / streaming parsers. Hard without GATs: indices or interior unsafe.
//!
//! **WORKED EXAMPLE:** See lab 02-04: `w.next(), Some([1, 2].as_slice())` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
pub trait LendingIterator {
    type Item<'a>
    where
        Self: 'a;

    fn next<'a>(&'a mut self) -> Option<Self::Item<'a>>;
}

pub struct Windows2<'data, T> {
    data: &'data [T],
    pos: usize,
}

impl<'data, T> Windows2<'data, T> {
    pub fn new(data: &'data [T]) -> Self {
        Windows2 { data, pos: 0 }
    }
}

impl<'data, T> LendingIterator for Windows2<'data, T> {
    type Item<'a> = &'a [T]
    where
        Self: 'a;

    fn next<'a>(&'a mut self) -> Option<Self::Item<'a>> {
        if self.pos + 2 > self.data.len() {
            return None;
        }
        let window = &self.data[self.pos..self.pos + 2];
        self.pos += 1;
        Some(window)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows2() {
        let data = [1, 2, 3, 4];
        let mut w = Windows2::new(&data);
        assert_eq!(w.next(), Some([1, 2].as_slice()));
        assert_eq!(w.next(), Some([2, 3].as_slice()));
        assert_eq!(w.next(), Some([3, 4].as_slice()));
        assert_eq!(w.next(), None);
    }
}

//! Lab 10-02 — Soundness documentation
//!
//! # Learn the hard way
//!
//! Safe constructors enforce invariants. `unsafe fn` is an escape hatch
//! with a written contract — `debug_assert` catches misuse in tests.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Index(usize);

impl Index {
    pub fn new(i: usize) -> Option<Self> {
        if i == 0 {
            None
        } else {
            Some(Index(i))
        }
    }

    pub fn get(self) -> usize {
        self.0
    }

    /// # Safety
    /// `i` must be non-zero.
    pub unsafe fn new_unchecked(i: usize) -> Self {
        debug_assert!(i != 0, "Index::new_unchecked requires non-zero");
        Index(i)
    }
}

pub fn get_at<'a, T>(xs: &'a [T], idx: Index) -> Option<&'a T> {
    xs.get(idx.get() - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_safe() {
        assert!(Index::new(0).is_none());
        let i = Index::new(2).unwrap();
        assert_eq!(get_at(&[10, 20, 30], i), Some(&20));
        assert_eq!(get_at(&[10], Index::new(2).unwrap()), None);
    }

    #[test]
    fn unchecked_nonzero() {
        let i = unsafe { Index::new_unchecked(1) };
        assert_eq!(i.get(), 1);
        assert_eq!(get_at(&[99], i), Some(&99));
    }
}

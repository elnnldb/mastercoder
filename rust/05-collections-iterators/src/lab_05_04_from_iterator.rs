//! Lab 05-04 — FromIterator
//!
//! # Learn the hard way
//!
//! `collect` is powered by `FromIterator`. Pick the target type to get
//! uniqueness (`BTreeSet`), fallibility (`Result<Vec<_>, E>`), etc.

use std::collections::BTreeSet;

pub fn unique_sorted(xs: Vec<i32>) -> BTreeSet<i32> {
    xs.into_iter().collect()
}

pub fn join_with(xs: &[&str], sep: &str) -> String {
    xs.join(sep)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique() {
        let s = unique_sorted(vec![3, 1, 2, 1]);
        assert_eq!(s.into_iter().collect::<Vec<_>>(), vec![1, 2, 3]);
    }

    #[test]
    fn join() {
        assert_eq!(join_with(&["a", "b", "c"], ","), "a,b,c");
    }
}

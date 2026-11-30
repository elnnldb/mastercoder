//! Lab 05-01 — Vec + HashMap entry
//!
//! # Learn the hard way
//!
//! `entry` API avoids double lookup. `with_capacity` avoids realloc thrash
//! when you know the size — measure before micro-optimizing cold paths.

use std::collections::HashMap;

pub fn frequencies(xs: &[&str]) -> HashMap<String, usize> {
    let mut m = HashMap::new();
    for &s in xs {
        *m.entry(s.to_string()).or_insert(0) += 1;
    }
    m
}

pub fn ensure_capacity(n: usize) -> Vec<u8> {
    Vec::with_capacity(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freq() {
        let m = frequencies(&["a", "b", "a"]);
        assert_eq!(m.get("a"), Some(&2));
        assert_eq!(m.get("b"), Some(&1));
    }

    #[test]
    fn capacity() {
        let v = ensure_capacity(100);
        assert!(v.capacity() >= 100);
        assert_eq!(v.len(), 0);
    }
}

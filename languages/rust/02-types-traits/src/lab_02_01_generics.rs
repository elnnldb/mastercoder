//! Lab 02-01 — Generics
//!
//! **WHY:** Generics monomorphize: each concrete type gets its own copy of the function. Fast, larger binary. Constraints (`T: Ord`) are where the real API design lives — ask only for what you need.
//!
//! **WORKED EXAMPLE:** See lab 02-01: `first(&[1, 2, 3]), Some(&1)` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
pub fn first<T>(xs: &[T]) -> Option<&T> {
    xs.first()
}

pub fn max_by_key<T, F, K>(xs: &[T], key: F) -> Option<&T>
where
    F: Fn(&T) -> K,
    K: Ord,
{
    xs.iter().max_by_key(|x| key(x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_works() {
        assert_eq!(first(&[1, 2, 3]), Some(&1));
        assert_eq!(first::<i32>(&[]), None);
    }

    #[test]
    fn max_by_key_works() {
        let words = ["aa", "b", "ccc"];
        assert_eq!(max_by_key(&words, |s| s.len()), Some(&"ccc"));
    }
}

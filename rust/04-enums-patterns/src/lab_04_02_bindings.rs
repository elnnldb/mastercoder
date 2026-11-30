//! Lab 04-02 — Bindings & guards
//!
//! **WHY:** Match guards (`if …`) refine arms without nested ifs. Order matters — first match wins. `if let` / `while let` for one-variant focus.
//!
//! **WORKED EXAMPLE:** See lab 04-02: `classify(0), "zero"` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
pub fn classify(n: i32) -> &'static str {
    match n {
        0 => "zero",
        n if n < 0 => "negative",
        n if n % 2 == 0 => "even",
        _ => "odd",
    }
}

pub fn first_even(xs: &[i32]) -> Option<i32> {
    for &x in xs {
        if x % 2 == 0 {
            return Some(x);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_works() {
        assert_eq!(classify(0), "zero");
        assert_eq!(classify(2), "even");
        assert_eq!(classify(3), "odd");
        assert_eq!(classify(-1), "negative");
    }

    #[test]
    fn first_even_works() {
        assert_eq!(first_even(&[1, 3, 4, 6]), Some(4));
        assert_eq!(first_even(&[1, 3]), None);
    }
}

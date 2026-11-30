//! Lab 01-03 — Higher-ranked trait bounds (HRTB)
//!
//! **WHY:** `for<'a> Fn(&'a str) -> R` means: the closure must work for *every* lifetime, not one lifetime chosen by the caller. Needed when you apply the same closure to many short-lived borrows inside the function. Hard mistake: writing `F: Fn(&'a str) -> R` with `'a` from outside —
//!
//! **WORKED EXAMPLE:** See lab 01-03: `(a, b), (1, 2)` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
/// Call `f` with two different short-lived borrows.
pub fn with_two_strs<F, R>(f: F) -> (R, R)
where
    F: for<'a> Fn(&'a str) -> R,
{
    (f("a"), f("bb"))
}

/// Apply an HRTB function pointer to `s` — do **not** reuse `with_two_strs`.
pub fn strlen_via_hrtb(s: &str) -> usize {
    // `str::len` already has the right higher-ranked shape.
    let f: for<'a> fn(&'a str) -> usize = str::len;
    f(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hrtb_call() {
        let (a, b) = with_two_strs(|s| s.len());
        assert_eq!((a, b), (1, 2));
    }

    #[test]
    fn strlen() {
        assert_eq!(strlen_via_hrtb("abcd"), 4);
    }
}

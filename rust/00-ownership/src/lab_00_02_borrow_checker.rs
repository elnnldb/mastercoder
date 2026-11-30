//! Lab 00-02 — Shared vs mutable borrows
//!
//! **WHY:** Alias rule (at any time for a given value): - many `&T` (shared, read-only), **XOR** - one `&mut T` (unique, writable) Lifetimes on returned references must not outlive the data they point at.
//!
//! **WORKED EXAMPLE:** See lab 00-02: `longest("hi", "hello"), "hello"` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
/// Return the longest of two string slices (by byte length).
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    // Same lifetime `'a` on both → result may point at either without lying.
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

/// Push `suffix` onto `buf` and return a slice of the whole buffer.
///
/// The output borrow is tied to `buf`'s mutable borrow — you cannot use
/// `buf` again until the returned `&str` dies. That is the point.
pub fn append_and_view<'a>(buf: &'a mut String, suffix: &str) -> &'a str {
    buf.push_str(suffix);
    // Coerce `&String` → `&str` while the exclusive borrow lives.
    buf.as_str()
}

/// Count how many items are `> threshold` without taking ownership.
///
/// `&[i32]` borrows the slice; elements are `Copy` but we still only read.
pub fn count_gt(xs: &[i32], threshold: i32) -> usize {
    xs.iter().filter(|&&x| x > threshold).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_picks() {
        assert_eq!(longest("hi", "hello"), "hello");
        assert_eq!(longest("abcd", "xy"), "abcd");
    }

    #[test]
    fn append_view() {
        let mut s = String::from("rust");
        let v = append_and_view(&mut s, "-lang");
        assert_eq!(v, "rust-lang");
    }

    #[test]
    fn count_gt_works() {
        assert_eq!(count_gt(&[1, 5, 3, 9], 4), 2);
    }
}

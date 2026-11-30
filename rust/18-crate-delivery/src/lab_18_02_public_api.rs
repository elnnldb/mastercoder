//! Lab 18-02 — Public API lock
//!
//! # Learn the hard way
//!
//! Everything `pub` is a semver promise. Keep helpers private. Seal what
//! you must. Review `pub use` before every release.

pub fn public_api(x: i32) -> i32 {
    helper(x)
}

fn helper(x: i32) -> i32 {
    x + 1
}

pub mod sealed {
    pub fn answer() -> i32 {
        42
    }

    fn secret_sauce() -> i32 {
        0
    }

    #[allow(dead_code)]
    pub(crate) fn only_in_crate() -> i32 {
        secret_sauce()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api() {
        assert_eq!(public_api(1), 2);
        assert_eq!(sealed::answer(), 42);
    }
}

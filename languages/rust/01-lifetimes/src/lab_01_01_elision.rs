//! Lab 01-01 — Lifetime elision
//!
//! **WHY:** Elision rules (memorize): 1. Each elided input reference gets its own lifetime. 2. If exactly one input `&`, that lifetime is assigned to all elided outputs. 3. If `&self` / `&mut self`, its lifetime is assigned to all elided outputs.
//!
//! **WORKED EXAMPLE:** See lab 01-01: `identity("x"), "x"` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
/// Elided: one input `&` → output gets the same lifetime.
pub fn identity(s: &str) -> &str {
    s
}

/// Two inputs — both annotated `'a` so either can be returned.
pub fn first_nonempty<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.is_empty() {
        b
    } else {
        a
    }
}

pub struct Holder {
    pub data: String,
}

impl Holder {
    /// Method elision: output tied to `&self`.
    pub fn as_str(&self) -> &str {
        self.data.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_works() {
        assert_eq!(identity("x"), "x");
    }

    #[test]
    fn first_nonempty_works() {
        assert_eq!(first_nonempty("", "b"), "b");
        assert_eq!(first_nonempty("a", "b"), "a");
    }

    #[test]
    fn holder_as_str() {
        let h = Holder {
            data: "ok".into(),
        };
        assert_eq!(h.as_str(), "ok");
    }
}

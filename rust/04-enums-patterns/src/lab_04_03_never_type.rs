//! Lab 04-03 — never type mindset
//!
//! **WHY:** `!` (never) and empty enums (`Void`) are uninhabited — no value exists. Matching them is vacuously exhaustive. Use this to prove `Result<T, Void>` is always `Ok` at the type level (like `Infallible`).
//!
//! **WORKED EXAMPLE:** See lab 04-03: `unwrap_infallible::<u8>(Ok(7)), 7` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
pub enum Void {}

pub fn absurd<T>(v: Void) -> T {
    match v {}
}

pub fn unwrap_infallible<T>(r: Result<T, Void>) -> T {
    match r {
        Ok(t) => t,
        Err(v) => absurd(v),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwrap_ok() {
        assert_eq!(unwrap_infallible::<u8>(Ok(7)), 7);
    }

    #[test]
    fn absurd_is_callable_in_type_system() {
        fn _check(_: fn(Void) -> i32) {}
        _check(absurd::<i32>);
    }
}

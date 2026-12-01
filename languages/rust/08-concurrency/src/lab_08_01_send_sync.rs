//! Lab 08-01 — Send / Sync mental model
//!
//! # Learn the hard way
//!
//! `Send` = can move to another thread. `Sync` = can share `&T` across threads.
//! `Rc` is neither. Compile-time bounds catch data races before runtime.

use std::rc::Rc;

pub fn is_send<T: Send>(_t: &T) -> bool {
    true
}

pub fn is_sync<T: Sync>(_t: &T) -> bool {
    true
}

pub fn not_send_value() -> Rc<i32> {
    Rc::new(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i32_is_send_sync() {
        assert!(is_send(&1_i32));
        assert!(is_sync(&1_i32));
    }

    #[test]
    fn rc_exists() {
        let r = not_send_value();
        assert_eq!(*r, 1);
    }
}

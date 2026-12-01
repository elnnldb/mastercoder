//! Lab 09-02 — Pin awareness
//!
//! # Learn the hard way
//!
//! Self-referential futures must not move once references into themselves
//! exist. `Pin` + `!Unpin` encode that. Prefer `pin!` over `new_unchecked`.

use std::marker::PhantomPinned;
use std::pin::{pin, Pin};

pub struct SelfRef {
    data: String,
    _pin: PhantomPinned,
}

impl SelfRef {
    pub fn new(data: String) -> Self {
        SelfRef {
            data,
            _pin: PhantomPinned,
        }
    }

    pub fn data(self: Pin<&Self>) -> &str {
        &self.get_ref().data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_read() {
        let pinned = pin!(SelfRef::new("pin-me".into()));
        assert_eq!(pinned.as_ref().data(), "pin-me");
    }
}

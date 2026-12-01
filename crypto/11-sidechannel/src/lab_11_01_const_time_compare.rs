//! Lab 11-01 — constant-time compare
//!
//! **WHY:** Early-exit byte compares leak secrets via timing. Use constant-time compare.
//!
//! **WORKED EXAMPLE:** wrap `subtle::ConstantTimeEq`; reject length mismatch without leaking body.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use subtle::ConstantTimeEq;

pub fn const_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    bool::from(a.ct_eq(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_and_unequal() {
        assert!(const_time_eq(b"abcd", b"abcd"));
        assert!(!const_time_eq(b"abcd", b"abce"));
        assert!(!const_time_eq(b"ab", b"abcd"));
    }
}

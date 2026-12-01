//! Lab 00-02 — Reject vs truncate
//!
//! **WHY:** Prefer reject over silent truncate for untrusted query text.
//! **WORKED EXAMPLE:** take_exact fails closed when len > max.
//! **HARD MODE:** Wipe; rebuild take_exact / take_lossy.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TakeError {
    TooLong { len: usize, max: usize },
}

pub fn take_exact(s: &str, max: usize) -> Result<&str, TakeError> {
    if s.len() > max {
        return Err(TakeError::TooLong { len: s.len(), max });
    }
    Ok(s)
}

/// Demonstrates the anti-pattern — do not use in lossless parsers.
pub fn take_lossy(s: &str, max: usize) -> &str {
    if s.len() <= max {
        s
    } else {
        &s[..max]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_ok() {
        assert_eq!(take_exact("abc", 3), Ok("abc"));
    }

    #[test]
    fn exact_rejects() {
        assert_eq!(
            take_exact("abcd", 3),
            Err(TakeError::TooLong { len: 4, max: 3 })
        );
    }

    #[test]
    fn lossy_silently_cuts() {
        assert_eq!(take_lossy("abcd", 3), "abc");
    }
}

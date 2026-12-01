//! Lab 11-02 — Gate apply
//!
//! **WHY:** Apply only the next monotonic migration version (fail closed).
//! **WORKED EXAMPLE:** gate_apply(current, next) → Ok/Err.
//! **HARD MODE:** Wipe; rebuild gate_apply.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateError {
    NotNext,
    AlreadyApplied,
}

/// `current` is None if no migrations yet; `next` must be current+1 (or 1).
pub fn gate_apply(current: Option<u32>, next: u32) -> Result<u32, GateError> {
    match current {
        None => {
            if next == 1 {
                Ok(1)
            } else {
                Err(GateError::NotNext)
            }
        }
        Some(c) if next == c => Err(GateError::AlreadyApplied),
        Some(c) if next == c + 1 => Ok(next),
        Some(_) => Err(GateError::NotNext),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_must_be_one() {
        assert_eq!(gate_apply(None, 1), Ok(1));
        assert_eq!(gate_apply(None, 2), Err(GateError::NotNext));
    }

    #[test]
    fn monotonic_next() {
        assert_eq!(gate_apply(Some(3), 4), Ok(4));
        assert_eq!(gate_apply(Some(3), 5), Err(GateError::NotNext));
    }

    #[test]
    fn rejects_replay() {
        assert_eq!(gate_apply(Some(2), 2), Err(GateError::AlreadyApplied));
    }
}

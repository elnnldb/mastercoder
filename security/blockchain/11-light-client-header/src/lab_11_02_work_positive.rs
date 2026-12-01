//! Lab 11-02 — per-header work must be positive
//!
//! **WHY:** Zero-work headers would let an attacker extend a chain without
//! cost and poison cumulative-work comparisons.
//! **WORKED EXAMPLE:** work=0 → Reject; sum([1,2,3])=6; reject list containing 0.
//! **HARD MODE:** Wipe; rebuild `accumulate_work`.
//! DEFENSIVE LAB — work units are abstract integers, not PoW digests.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkErr {
    ZeroWork { index: usize },
    Empty,
    Overflow,
}

pub fn work_ok(w: u64) -> bool {
    w > 0
}

pub fn require_positive(w: u64) -> Result<u64, WorkErr> {
    if w == 0 {
        Err(WorkErr::ZeroWork { index: 0 })
    } else {
        Ok(w)
    }
}

/// Accumulate header works; fail closed on any zero or overflow.
pub fn accumulate_work(works: &[u64]) -> Result<u64, WorkErr> {
    if works.is_empty() {
        return Err(WorkErr::Empty);
    }
    let mut total = 0u64;
    for (i, &w) in works.iter().enumerate() {
        if w == 0 {
            return Err(WorkErr::ZeroWork { index: i });
        }
        total = total.checked_add(w).ok_or(WorkErr::Overflow)?;
    }
    Ok(total)
}

/// Compare two cumulative-work totals; Ok(true) if candidate strictly heavier.
pub fn prefers_heavier(current: u64, candidate: u64) -> Result<bool, WorkErr> {
    if current == 0 || candidate == 0 {
        return Err(WorkErr::ZeroWork { index: 0 });
    }
    Ok(candidate > current)
}

/// Best-effort "work score" from leading-zero difficulty bits (toy).
pub fn work_from_leading_zeros(zeros: u32) -> Result<u64, WorkErr> {
    if zeros == 0 {
        return Err(WorkErr::ZeroWork { index: 0 });
    }
    1u64
        .checked_shl(zeros.min(63))
        .ok_or(WorkErr::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_checks() {
        assert!(work_ok(1));
        assert!(!work_ok(0));
        assert_eq!(require_positive(7).unwrap(), 7);
        assert_eq!(require_positive(0), Err(WorkErr::ZeroWork { index: 0 }));
    }

    #[test]
    fn accumulate_and_reject_zero_in_list() {
        assert_eq!(accumulate_work(&[1, 2, 3]).unwrap(), 6);
        assert_eq!(accumulate_work(&[]), Err(WorkErr::Empty));
        assert_eq!(
            accumulate_work(&[4, 0, 1]),
            Err(WorkErr::ZeroWork { index: 1 })
        );
    }

    #[test]
    fn heavier_and_leading_zeros() {
        assert_eq!(prefers_heavier(10, 11).unwrap(), true);
        assert_eq!(prefers_heavier(10, 10).unwrap(), false);
        assert!(prefers_heavier(0, 1).is_err());
        assert_eq!(work_from_leading_zeros(3).unwrap(), 8);
        assert_eq!(
            work_from_leading_zeros(0),
            Err(WorkErr::ZeroWork { index: 0 })
        );
    }
}

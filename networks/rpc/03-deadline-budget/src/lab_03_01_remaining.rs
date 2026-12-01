//! Lab 03-01 — Deadline remaining budget
//!
//! **WHY:** Calling with a past deadline wastes work and confuses retries.
//! **WORKED EXAMPLE:** remaining = deadline − now; None means expired.
//! **HARD MODE:** Wipe; rebuild remaining/expired/clamp helpers.
//! Host façade — deadline math without a live stub stack.

/// Remaining milliseconds before `deadline_ms`, if still in the future.
pub fn remaining_ms(deadline_ms: u64, now_ms: u64) -> Option<u64> {
    deadline_ms.checked_sub(now_ms).filter(|r| *r > 0)
}

pub fn expired(deadline_ms: u64, now_ms: u64) -> bool {
    remaining_ms(deadline_ms, now_ms).is_none()
}

/// Clamp a caller-supplied timeout so it never exceeds remaining budget.
pub fn clamp_timeout_ms(requested: u64, deadline_ms: u64, now_ms: u64) -> Option<u64> {
    let left = remaining_ms(deadline_ms, now_ms)?;
    if requested == 0 {
        return None;
    }
    Some(requested.min(left))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remaining_positive() {
        assert_eq!(remaining_ms(1500, 1000), Some(500));
        assert!(!expired(1500, 1000));
    }

    #[test]
    fn past_deadline() {
        assert_eq!(remaining_ms(1000, 1000), None);
        assert!(expired(900, 1000));
    }

    #[test]
    fn clamp_respects_budget() {
        assert_eq!(clamp_timeout_ms(800, 1500, 1000), Some(500));
        assert_eq!(clamp_timeout_ms(100, 1500, 1000), Some(100));
        assert!(clamp_timeout_ms(100, 1000, 1000).is_none());
        assert!(clamp_timeout_ms(0, 1500, 1000).is_none());
    }
}

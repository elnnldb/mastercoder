//! Lab 14-02 — Timeout abort
//!
//! **WHY:** Latency budgets abort hung mock inference calls.
//! **WORKED EXAMPLE:** Deadline check with elapsed millis (no real sleep required).
//! **HARD MODE:** Wipe; rebuild Deadline.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deadline {
    pub timeout_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Poll {
    Ok,
    TimedOut,
}

impl Deadline {
    pub fn check(&self, elapsed_ms: u64) -> Poll {
        if elapsed_ms >= self.timeout_ms {
            Poll::TimedOut
        } else {
            Poll::Ok
        }
    }
}

pub fn should_abort(deadline: Deadline, elapsed_ms: u64) -> bool {
    matches!(deadline.check(elapsed_ms), Poll::TimedOut)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn under_timeout() {
        let d = Deadline { timeout_ms: 1000 };
        assert_eq!(d.check(999), Poll::Ok);
        assert!(!should_abort(d, 0));
    }

    #[test]
    fn at_or_over_timeout() {
        let d = Deadline { timeout_ms: 100 };
        assert_eq!(d.check(100), Poll::TimedOut);
        assert!(should_abort(d, 150));
    }
}

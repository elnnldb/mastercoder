//! Lab 10-01 — Request deadline check
//!
//! **WHY:** Every upstream call needs a hard deadline.
//! **WORKED EXAMPLE:** Remaining deadline math.
//! **HARD MODE:** Wipe; rebuild deadline helpers.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deadline {
    pub start_ms: u64,
    pub budget_ms: u64,
}

impl Deadline {
    pub fn remaining(self, now_ms: u64) -> Option<u64> {
        let elapsed = now_ms.saturating_sub(self.start_ms);
        if elapsed >= self.budget_ms {
            None
        } else {
            Some(self.budget_ms - elapsed)
        }
    }

    pub fn expired(self, now_ms: u64) -> bool {
        self.remaining(now_ms).is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_remaining() {
        let d = Deadline { start_ms: 100, budget_ms: 50 };
        assert_eq!(d.remaining(120), Some(30));
        assert!(d.expired(150));
        assert!(d.expired(200));
    }
}

//! Lab 03-01 — Slow start grace window
//!
//! **WHY:** Slow boots fail liveness unless startup grace covers them.
//! **WORKED EXAMPLE:** Within grace, startup failures do not kill.
//! **HARD MODE:** Wipe; rebuild grace check.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartupWindow {
    pub grace_secs: u32,
    pub started_at_secs: u32,
}

impl StartupWindow {
    pub fn within_grace(&self, now_secs: u32) -> bool {
        now_secs < self.started_at_secs.saturating_add(self.grace_secs)
    }

    pub fn allow_startup_failure(&self, now_secs: u32) -> bool {
        self.within_grace(now_secs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failures_ok_inside_grace() {
        let w = StartupWindow {
            grace_secs: 60,
            started_at_secs: 0,
        };
        assert!(w.allow_startup_failure(30));
    }

    #[test]
    fn past_grace_no_free_pass() {
        let w = StartupWindow {
            grace_secs: 10,
            started_at_secs: 0,
        };
        assert!(!w.allow_startup_failure(11));
    }
}

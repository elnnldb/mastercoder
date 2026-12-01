//! Lab 04-02 — Outlier ejection sketch
//!
//! **WHY:** Consecutive failures eject an endpoint from the pool temporarily.
//! **WORKED EXAMPLE:** Failure counter → eject / reinstate.
//! **HARD MODE:** Wipe; rebuild ejection state.

#[derive(Debug, Clone)]
pub struct OutlierTracker {
    pub consecutive_failures: u32,
    pub eject_threshold: u32,
    pub ejected: bool,
}

impl OutlierTracker {
    pub fn new(eject_threshold: u32) -> Self {
        Self {
            consecutive_failures: 0,
            eject_threshold,
            ejected: false,
        }
    }

    pub fn on_success(&mut self) {
        self.consecutive_failures = 0;
        self.ejected = false;
    }

    pub fn on_failure(&mut self) {
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
        if self.consecutive_failures >= self.eject_threshold {
            self.ejected = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ejects_after_threshold() {
        let mut t = OutlierTracker::new(3);
        t.on_failure();
        t.on_failure();
        assert!(!t.ejected);
        t.on_failure();
        assert!(t.ejected);
    }

    #[test]
    fn success_clears() {
        let mut t = OutlierTracker::new(2);
        t.on_failure();
        t.on_failure();
        assert!(t.ejected);
        t.on_success();
        assert!(!t.ejected);
        assert_eq!(t.consecutive_failures, 0);
    }
}

//! Lab 01-02 — Failure threshold gate
//!
//! **WHY:** One flake should not restart; consecutive failures gate restart.
//! **WORKED EXAMPLE:** Track consecutive failures vs threshold.
//! **HARD MODE:** Wipe; rebuild threshold gate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThresholdGate {
    pub failure_threshold: u32,
    pub consecutive_failures: u32,
}

impl ThresholdGate {
    pub fn new(failure_threshold: u32) -> Result<Self, &'static str> {
        if failure_threshold == 0 {
            return Err("failure_threshold must be > 0");
        }
        Ok(Self {
            failure_threshold,
            consecutive_failures: 0,
        })
    }

    pub fn observe(&mut self, ok: bool) -> bool {
        if ok {
            self.consecutive_failures = 0;
            false
        } else {
            self.consecutive_failures = self.consecutive_failures.saturating_add(1);
            self.consecutive_failures >= self.failure_threshold
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_threshold() {
        assert!(ThresholdGate::new(0).is_err());
    }

    #[test]
    fn trips_at_threshold() {
        let mut g = ThresholdGate::new(3).unwrap();
        assert!(!g.observe(false));
        assert!(!g.observe(false));
        assert!(g.observe(false));
    }

    #[test]
    fn success_resets() {
        let mut g = ThresholdGate::new(2).unwrap();
        assert!(!g.observe(false));
        assert!(!g.observe(true));
        assert!(!g.observe(false));
        assert!(g.observe(false));
    }
}

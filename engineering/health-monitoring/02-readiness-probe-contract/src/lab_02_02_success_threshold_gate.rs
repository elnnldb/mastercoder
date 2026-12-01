//! Lab 02-02 — Success threshold gate
//!
//! **WHY:** Flapping readiness needs consecutive successes before re-join LB.
//! **WORKED EXAMPLE:** success_threshold flips ready true.
//! **HARD MODE:** Wipe; rebuild SuccessGate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SuccessGate {
    pub success_threshold: u32,
    pub consecutive_successes: u32,
    pub ready: bool,
}

impl SuccessGate {
    pub fn new(success_threshold: u32) -> Result<Self, &'static str> {
        if success_threshold == 0 {
            return Err("success_threshold must be > 0");
        }
        Ok(Self {
            success_threshold,
            consecutive_successes: 0,
            ready: false,
        })
    }

    pub fn observe(&mut self, ok: bool) -> bool {
        if ok {
            self.consecutive_successes = self.consecutive_successes.saturating_add(1);
            if self.consecutive_successes >= self.success_threshold {
                self.ready = true;
            }
        } else {
            self.consecutive_successes = 0;
            self.ready = false;
        }
        self.ready
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_consecutive_successes() {
        let mut g = SuccessGate::new(2).unwrap();
        assert!(!g.observe(true));
        assert!(g.observe(true));
    }

    #[test]
    fn failure_clears_ready() {
        let mut g = SuccessGate::new(1).unwrap();
        assert!(g.observe(true));
        assert!(!g.observe(false));
    }
}

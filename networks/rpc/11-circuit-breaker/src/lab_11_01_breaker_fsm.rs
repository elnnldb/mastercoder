//! Lab 11-01 — Circuit breaker FSM
//!
//! **WHY:** Hammering a down dependency amplifies outages.
//! **HARD MODE:** Wipe; rebuild Breaker.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { Closed, Open, HalfOpen }

#[derive(Debug)]
pub struct Breaker {
    pub state: State,
    failures: u32,
    threshold: u32,
    opened_at_ms: u64,
    cooldown_ms: u64,
}

impl Breaker {
    pub fn new(threshold: u32, cooldown_ms: u64) -> Self {
        Self {
            state: State::Closed,
            failures: 0,
            threshold: threshold.max(1),
            opened_at_ms: 0,
            cooldown_ms,
        }
    }

    pub fn on_success(&mut self) {
        self.failures = 0;
        self.state = State::Closed;
    }

    pub fn on_failure(&mut self, now_ms: u64) {
        self.failures = self.failures.saturating_add(1);
        if self.failures >= self.threshold {
            self.state = State::Open;
            self.opened_at_ms = now_ms;
        }
    }

    pub fn allow(&mut self, now_ms: u64) -> bool {
        match self.state {
            State::Closed | State::HalfOpen => true,
            State::Open => {
                if now_ms.saturating_sub(self.opened_at_ms) >= self.cooldown_ms {
                    self.state = State::HalfOpen;
                    true
                } else {
                    false
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_and_cools_down() {
        let mut b = Breaker::new(2, 100);
        assert!(b.allow(0));
        b.on_failure(10);
        b.on_failure(11);
        assert_eq!(b.state, State::Open);
        assert!(!b.allow(50));
        assert!(b.allow(120));
        assert_eq!(b.state, State::HalfOpen);
        b.on_success();
        assert_eq!(b.state, State::Closed);
    }
}

//! Lab 11-01 — Closed → open on failures
//!
//! **WHY:** Stop calling a failing upstream after a threshold.
//! **WORKED EXAMPLE:** Failure count opens the breaker.
//! **HARD MODE:** Wipe; rebuild closed/open transition.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Closed,
    Open,
    HalfOpen,
}

#[derive(Debug, Clone)]
pub struct Breaker {
    pub state: State,
    pub failures: u32,
    pub open_after: u32,
}

impl Breaker {
    pub fn new(open_after: u32) -> Self {
        Self {
            state: State::Closed,
            failures: 0,
            open_after,
        }
    }

    pub fn allow_request(&self) -> bool {
        !matches!(self.state, State::Open)
    }

    pub fn on_success(&mut self) {
        self.failures = 0;
        self.state = State::Closed;
    }

    pub fn on_failure(&mut self) {
        self.failures = self.failures.saturating_add(1);
        if self.failures >= self.open_after {
            self.state = State::Open;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_after_failures() {
        let mut b = Breaker::new(2);
        assert!(b.allow_request());
        b.on_failure();
        assert_eq!(b.state, State::Closed);
        b.on_failure();
        assert_eq!(b.state, State::Open);
        assert!(!b.allow_request());
    }
}

//! Lab 11-02 — Half-open probe + recover
//!
//! **WHY:** After a cool-down, probe once; success closes, failure re-opens.
//! **WORKED EXAMPLE:** Open → half-open → closed/open.
//! **HARD MODE:** Wipe; rebuild half-open transitions.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Closed,
    Open,
    HalfOpen,
}

#[derive(Debug, Clone)]
pub struct Breaker {
    pub state: State,
    pub opened_at: u64,
    pub cool_down_ms: u64,
}

impl Breaker {
    pub fn new(cool_down_ms: u64) -> Self {
        Self {
            state: State::Closed,
            opened_at: 0,
            cool_down_ms,
        }
    }

    pub fn trip(&mut self, now: u64) {
        self.state = State::Open;
        self.opened_at = now;
    }

    pub fn on_tick(&mut self, now: u64) {
        if self.state == State::Open && now.saturating_sub(self.opened_at) >= self.cool_down_ms {
            self.state = State::HalfOpen;
        }
    }

    pub fn allow_request(&self) -> bool {
        matches!(self.state, State::Closed | State::HalfOpen)
    }

    pub fn on_probe_result(&mut self, success: bool) {
        if self.state != State::HalfOpen {
            return;
        }
        if success {
            self.state = State::Closed;
        } else {
            self.state = State::Open;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_open_recover_or_reopen() {
        let mut b = Breaker::new(100);
        b.trip(0);
        assert!(!b.allow_request());
        b.on_tick(100);
        assert_eq!(b.state, State::HalfOpen);
        assert!(b.allow_request());
        b.on_probe_result(true);
        assert_eq!(b.state, State::Closed);

        b.trip(200);
        b.on_tick(300);
        b.on_probe_result(false);
        assert_eq!(b.state, State::Open);
    }
}

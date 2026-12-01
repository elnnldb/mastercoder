//! Closed/Open/HalfOpen breaker with host clock.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { Closed, Open, HalfOpen }

#[derive(Debug, Clone)]
pub struct Breaker {
    pub state: State,
    pub failures: u32,
    pub trip_after: u32,
    pub opened_at: u64,
    pub cooldown_ms: u64,
}

impl Breaker {
    pub fn new(trip_after: u32, cooldown_ms: u64) -> Result<Self, &'static str> {
        if trip_after == 0 || cooldown_ms == 0 { return Err("bad-config"); }
        Ok(Self { state: State::Closed, failures: 0, trip_after, opened_at: 0, cooldown_ms })
    }

    pub fn on_success(&mut self, now: u64) {
        match self.state {
            State::HalfOpen => { self.state = State::Closed; self.failures = 0; }
            State::Closed => { self.failures = 0; }
            State::Open => { let _ = now; }
        }
    }

    pub fn on_failure(&mut self, now: u64) {
        match self.state {
            State::Closed => {
                self.failures = self.failures.saturating_add(1);
                if self.failures >= self.trip_after {
                    self.state = State::Open;
                    self.opened_at = now;
                }
            }
            State::HalfOpen => { self.state = State::Open; self.opened_at = now; }
            State::Open => {}
        }
    }

    pub fn allow(&mut self, now: u64) -> bool {
        match self.state {
            State::Closed | State::HalfOpen => true,
            State::Open => {
                if now.saturating_sub(self.opened_at) >= self.cooldown_ms {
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
    fn trips_opens_half_open_closes() {
        let mut b = Breaker::new(2, 100).unwrap();
        b.on_failure(0);
        b.on_failure(1);
        assert_eq!(b.state, State::Open);
        assert!(!b.allow(50));
        assert!(b.allow(150));
        assert_eq!(b.state, State::HalfOpen);
        b.on_success(151);
        assert_eq!(b.state, State::Closed);
    }

    #[test]
    fn probe_failure_reopens() {
        let mut b = Breaker::new(1, 10).unwrap();
        b.on_failure(0);
        assert!(b.allow(20));
        b.on_failure(21);
        assert_eq!(b.state, State::Open);
    }
}

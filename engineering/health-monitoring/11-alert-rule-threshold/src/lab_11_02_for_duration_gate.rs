//! Lab 11-02 — For duration gate
//!
//! **WHY:** Transient spikes should not page; require sustained truth.
//! **WORKED EXAMPLE:** Pending timer until `for_secs` elapsed.
//! **HARD MODE:** Wipe; rebuild ForGate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertState {
    Inactive,
    Pending,
    Firing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForGate {
    pub for_secs: u64,
    pub pending_secs: u64,
    pub state: AlertState,
}

impl ForGate {
    pub fn new(for_secs: u64) -> Self {
        Self {
            for_secs,
            pending_secs: 0,
            state: AlertState::Inactive,
        }
    }

    pub fn tick(&mut self, expr_true: bool, delta_secs: u64) -> AlertState {
        if !expr_true {
            self.pending_secs = 0;
            self.state = AlertState::Inactive;
            return self.state;
        }
        self.pending_secs = self.pending_secs.saturating_add(delta_secs);
        if self.pending_secs >= self.for_secs {
            self.state = AlertState::Firing;
        } else {
            self.state = AlertState::Pending;
        }
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fires_after_for() {
        let mut g = ForGate::new(60);
        assert_eq!(g.tick(true, 30), AlertState::Pending);
        assert_eq!(g.tick(true, 30), AlertState::Firing);
    }

    #[test]
    fn clears_on_false() {
        let mut g = ForGate::new(60);
        g.tick(true, 50);
        assert_eq!(g.tick(false, 10), AlertState::Inactive);
    }
}

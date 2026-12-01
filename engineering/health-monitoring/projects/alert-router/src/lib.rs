//! Alert router — for-gate + severity channel.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertState {
    Inactive,
    Pending,
    Firing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    LogDigest,
    Ticket,
    Pager,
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

    pub fn tick(&mut self, expr_true: bool, delta: u64) -> AlertState {
        if !expr_true {
            self.pending_secs = 0;
            self.state = AlertState::Inactive;
            return self.state;
        }
        self.pending_secs = self.pending_secs.saturating_add(delta);
        self.state = if self.pending_secs >= self.for_secs {
            AlertState::Firing
        } else {
            AlertState::Pending
        };
        self.state
    }
}

pub fn route(sev: Severity) -> Channel {
    match sev {
        Severity::Critical => Channel::Pager,
        Severity::Warning => Channel::Ticket,
        Severity::Info => Channel::LogDigest,
    }
}

pub fn dispatch(state: AlertState, sev: Severity) -> Option<Channel> {
    if state == AlertState::Firing {
        Some(route(sev))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fires_then_pages() {
        let mut g = ForGate::new(30);
        assert_eq!(g.tick(true, 20), AlertState::Pending);
        assert_eq!(dispatch(g.state, Severity::Critical), None);
        assert_eq!(g.tick(true, 10), AlertState::Firing);
        assert_eq!(dispatch(g.state, Severity::Critical), Some(Channel::Pager));
    }

    #[test]
    fn warning_tickets() {
        assert_eq!(route(Severity::Warning), Channel::Ticket);
    }
}

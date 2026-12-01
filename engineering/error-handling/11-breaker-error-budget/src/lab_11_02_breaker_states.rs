//! Lab 11-02 — Circuit breaker state machine
//!
//! **WHY:** Without half-open probes, breakers flap or stay open forever.
//! **WORKED EXAMPLE:** Closed→Open→HalfOpen→Closed with thresholds.
//! **HARD MODE:** Unknown events fail closed.
//!
//! Failure modes: skip-half-open · open-without-threshold · bad-event

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Closed,
    Open,
    HalfOpen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Success,
    Failure,
    TimerExpired,
    ProbeSuccess,
    ProbeFailure,
}

pub fn transition(state: State, event: Event, err_bps: u32, trip_bps: u32) -> Result<State, &'static str> {
    if trip_bps == 0 || trip_bps > 10_000 {
        return Err("bad-trip");
    }
    Ok(match (state, event) {
        (State::Closed, Event::Failure) if err_bps >= trip_bps => State::Open,
        (State::Closed, Event::Failure) => State::Closed,
        (State::Closed, Event::Success) => State::Closed,
        (State::Open, Event::TimerExpired) => State::HalfOpen,
        (State::HalfOpen, Event::ProbeSuccess) => State::Closed,
        (State::HalfOpen, Event::ProbeFailure) => State::Open,
        (State::Open, Event::Success) | (State::Open, Event::Failure) => State::Open,
        (State::HalfOpen, Event::Success) | (State::HalfOpen, Event::Failure) => {
            return Err("use-probe-events")
        }
        (State::Closed, Event::TimerExpired) => State::Closed,
        (State::Closed, Event::ProbeSuccess) | (State::Closed, Event::ProbeFailure) => {
            return Err("bad-event")
        }
        (State::Open, Event::ProbeSuccess) | (State::Open, Event::ProbeFailure) => {
            return Err("bad-event")
        }
        (State::HalfOpen, Event::TimerExpired) => State::HalfOpen,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trips_and_recovers() {
        assert_eq!(
            transition(State::Closed, Event::Failure, 6000, 5000).unwrap(),
            State::Open
        );
        assert_eq!(
            transition(State::Open, Event::TimerExpired, 0, 5000).unwrap(),
            State::HalfOpen
        );
        assert_eq!(
            transition(State::HalfOpen, Event::ProbeSuccess, 0, 5000).unwrap(),
            State::Closed
        );
    }

    #[test]
    fn probe_failure_reopens() {
        assert_eq!(
            transition(State::HalfOpen, Event::ProbeFailure, 0, 5000).unwrap(),
            State::Open
        );
    }

    #[test]
    fn bad_inputs_closed() {
        assert_eq!(
            transition(State::Closed, Event::Failure, 100, 0),
            Err("bad-trip")
        );
        assert_eq!(
            transition(State::HalfOpen, Event::Success, 0, 5000),
            Err("use-probe-events")
        );
    }
}

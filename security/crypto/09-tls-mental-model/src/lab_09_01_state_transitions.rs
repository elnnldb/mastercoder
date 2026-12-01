//! Lab 09-01 — TLS handshake state transitions (sketch)
//!
//! **WHY:** You will debug TLS forever. A simplified state machine builds intuition.
//! This is NOT a TLS implementation.
//!
//! **WORKED EXAMPLE:** ClientHello → ServerHello → Finished path.
//!
//! **HARD MODE:** blank and rebuild in 48h.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TlsState {
    Start,
    WaitServerHello,
    WaitFinished,
    Connected,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    SendClientHello,
    RecvServerHello,
    RecvFinished,
    Fail,
}

pub fn step(state: TlsState, event: Event) -> TlsState {
    if event == Event::Fail {
        return TlsState::Error;
    }
    match (state, event) {
        (TlsState::Start, Event::SendClientHello) => TlsState::WaitServerHello,
        (TlsState::WaitServerHello, Event::RecvServerHello) => TlsState::WaitFinished,
        (TlsState::WaitFinished, Event::RecvFinished) => TlsState::Connected,
        _ => TlsState::Error,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        let mut s = TlsState::Start;
        s = step(s, Event::SendClientHello);
        s = step(s, Event::RecvServerHello);
        s = step(s, Event::RecvFinished);
        assert_eq!(s, TlsState::Connected);
    }

    #[test]
    fn fail_goes_error() {
        assert_eq!(
            step(TlsState::WaitServerHello, Event::Fail),
            TlsState::Error
        );
    }

    #[test]
    fn illegal_transition_errors() {
        assert_eq!(
            step(TlsState::Start, Event::RecvFinished),
            TlsState::Error
        );
    }
}

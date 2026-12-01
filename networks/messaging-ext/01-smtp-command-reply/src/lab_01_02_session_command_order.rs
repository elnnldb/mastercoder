//! Lab 01-02 — SMTP session command order gate
//!
//! **WHY:** EHLO → MAIL → RCPT(+ ) → DATA is the legal envelope path (RFC 5321).
//! **WORKED EXAMPLE:** Advance state machine; reject out-of-order commands.
//! **HARD MODE:** Wipe; rebuild — defensive interop, not spam automation.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Connected,
    Greeted,
    MailFrom,
    RcptTo,
    DataReady,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    Ehlo,
    Mail,
    Rcpt,
    Data,
    Quit,
}

pub fn apply(state: State, cmd: Cmd) -> Option<State> {
    match (state, cmd) {
        (State::Connected, Cmd::Ehlo) => Some(State::Greeted),
        (State::Greeted, Cmd::Mail) => Some(State::MailFrom),
        (State::MailFrom, Cmd::Rcpt) => Some(State::RcptTo),
        (State::RcptTo, Cmd::Rcpt) => Some(State::RcptTo),
        (State::RcptTo, Cmd::Data) => Some(State::DataReady),
        (_, Cmd::Quit) => Some(State::Connected),
        _ => None,
    }
}

pub fn expected_success_code(cmd: Cmd) -> u16 {
    match cmd {
        Cmd::Ehlo => 250,
        Cmd::Mail => 250,
        Cmd::Rcpt => 250,
        Cmd::Data => 354,
        Cmd::Quit => 221,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        let mut s = State::Connected;
        s = apply(s, Cmd::Ehlo).unwrap();
        s = apply(s, Cmd::Mail).unwrap();
        s = apply(s, Cmd::Rcpt).unwrap();
        s = apply(s, Cmd::Rcpt).unwrap();
        s = apply(s, Cmd::Data).unwrap();
        assert_eq!(s, State::DataReady);
        assert_eq!(expected_success_code(Cmd::Data), 354);
    }

    #[test]
    fn rejects_data_before_rcpt() {
        let s = apply(State::Connected, Cmd::Ehlo).unwrap();
        let s = apply(s, Cmd::Mail).unwrap();
        assert!(apply(s, Cmd::Data).is_none());
    }
}

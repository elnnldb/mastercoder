//! Lab 01-01 — ptrace attach state machine (host façade)
//! Failure modes: double-attach · detach-running · bad-transition
//! **FIDELITY:** No live ptrace; models debugger attach lifecycle.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { Detached, Attaching, Stopped, RunningTraced, Detaching }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ev { Attach, AttachOk, AttachFail, Cont, Stop, Detach, DetachOk }

pub fn transition(s: State, e: Ev) -> Result<State, &'static str> {
    Ok(match (s, e) {
        (State::Detached, Ev::Attach) => State::Attaching,
        (State::Attaching, Ev::AttachOk) => State::Stopped,
        (State::Attaching, Ev::AttachFail) => State::Detached,
        (State::Stopped, Ev::Cont) => State::RunningTraced,
        (State::RunningTraced, Ev::Stop) => State::Stopped,
        (State::Stopped, Ev::Detach) => State::Detaching,
        (State::Detaching, Ev::DetachOk) => State::Detached,
        (State::Detached, Ev::Detach) => return Err("detach-running"),
        (State::Attaching, Ev::Attach) | (State::Stopped, Ev::Attach) | (State::RunningTraced, Ev::Attach) => return Err("double-attach"),
        _ => return Err("bad-transition"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn happy_path() {
        let mut s = State::Detached;
        s = transition(s, Ev::Attach).unwrap();
        s = transition(s, Ev::AttachOk).unwrap();
        assert_eq!(s, State::Stopped);
        s = transition(s, Ev::Cont).unwrap();
        s = transition(s, Ev::Stop).unwrap();
        s = transition(s, Ev::Detach).unwrap();
        s = transition(s, Ev::DetachOk).unwrap();
        assert_eq!(s, State::Detached);
    }
    #[test]
    fn double_attach() {
        assert_eq!(transition(State::Stopped, Ev::Attach), Err("double-attach"));
    }
}

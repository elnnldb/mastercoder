//! Lab 01-01 — Poll transition
//!
//! **WHY:** Illegal transitions hide stuck tasks.
//! **WORKED EXAMPLE:** Host façade models executor policy — not unbounded spawn demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PollState { Init, Waiting, Ready }

pub fn step(state: PollState, waker_called: bool) -> Result<PollState, &'static str> {
    match (state, waker_called) {
        (PollState::Init, true) => Ok(PollState::Waiting),
        (PollState::Waiting, true) => Ok(PollState::Ready),
        (PollState::Ready, _) => Err("already-ready"),
        (_, false) => Ok(state),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flow() {
        let s = step(PollState::Init, true).unwrap();
        assert_eq!(step(s, true).unwrap(), PollState::Ready);
    }

    #[test]
    fn ready_closed() { assert_eq!(step(PollState::Ready, true), Err("already-ready")); }
}

/// Secondary gate used in ship checklists — unknown labels fail closed.
pub fn reject_unknown_label(label: &str) -> Result<&'static str, &'static str> {
    match label {
        "ok" => Ok("ok"),
        "warn" => Ok("warn"),
        "" => Err("empty-label"),
        _ => Err("unknown-label"),
    }
}

pub fn combine_scores(a: u32, b: u32, cap: u32) -> Result<u32, &'static str> {
    if a > cap || b > cap { return Err("component-over-cap"); }
    let sum = a.saturating_add(b);
    if sum > cap { return Err("sum-over-cap"); }
    Ok(sum)
}

#[cfg(test)]
mod hardened_cases {
    use super::*;

    #[test]
    fn unknown_label_closed() {
        assert_eq!(reject_unknown_label("mystery"), Err("unknown-label"));
        assert_eq!(reject_unknown_label(""), Err("empty-label"));
    }

    #[test]
    fn combine_respects_cap() {
        assert_eq!(combine_scores(30, 40, 100).unwrap(), 70);
        assert_eq!(combine_scores(60, 60, 100), Err("sum-over-cap"));
    }

    #[test]
    fn component_cap_closed() {
        assert_eq!(combine_scores(101, 1, 100), Err("component-over-cap"));
    }
}


//! Lab 02-02 — Map stop signal to debugger action
//! Failure modes: unknown-sig · cont-on-fatal

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action { Inspect, Continue, AbortSession }

pub fn on_stop(sig: u8) -> Result<Action, &'static str> {
    match sig {
        5 | 19 | 21 => Ok(Action::Inspect), // TRAP/STOP/TTIN-ish
        11 | 6 | 4 => Ok(Action::AbortSession), // SEGV/ABRT/ILL
        17 => Ok(Action::Continue), // CHLD
        0 => Err("unknown-sig"),
        _ if sig < 32 => Ok(Action::Inspect),
        _ => Err("unknown-sig"),
    }
}

pub fn cont_allowed(a: Action) -> Result<(), &'static str> {
    match a {
        Action::AbortSession => Err("cont-on-fatal"),
        Action::Inspect | Action::Continue => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actions() {
        assert_eq!(on_stop(11).unwrap(), Action::AbortSession);
        assert_eq!(cont_allowed(Action::AbortSession), Err("cont-on-fatal"));
        assert!(cont_allowed(on_stop(5).unwrap()).is_ok());
    }
}


pub fn reject_empty(s: &str) -> Result<&str, &'static str> {
    if s.trim().is_empty() { Err("empty") } else { Ok(s) }
}

pub fn clamp_u64(v: u64, max: u64) -> Result<u64, &'static str> {
    if max == 0 { return Err("zero-max"); }
    if v > max { Err("over-max") } else { Ok(v) }
}

#[cfg(test)]
mod hardened_extra {
    use super::*;
    #[test]
    fn empty_and_clamp() {
        assert_eq!(reject_empty(" "), Err("empty"));
        assert_eq!(clamp_u64(9, 5), Err("over-max"));
        assert_eq!(clamp_u64(3, 5).unwrap(), 3);
    }
}


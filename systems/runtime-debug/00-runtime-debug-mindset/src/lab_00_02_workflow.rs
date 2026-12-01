//! Lab 00-02 — Triage workflow order
//! Failure modes: skip-repro · dump-before-redact · empty

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step { Repro, Capture, Redact, Symbolicate, RootCause }

pub fn next_ok(done: &[Step], next: Step) -> Result<(), &'static str> {
    if done.is_empty() && next != Step::Repro { return Err("skip-repro"); }
    match next {
        Step::Capture if !done.contains(&Step::Repro) => Err("skip-repro"),
        Step::Symbolicate if !done.contains(&Step::Redact) && done.contains(&Step::Capture) => Err("dump-before-redact"),
        Step::Redact if !done.contains(&Step::Capture) => Err("no-capture"),
        Step::RootCause if !done.contains(&Step::Symbolicate) => Err("no-syms"),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order() {
        assert_eq!(next_ok(&[], Step::Capture), Err("skip-repro"));
        assert!(next_ok(&[Step::Repro], Step::Capture).is_ok());
        assert_eq!(next_ok(&[Step::Repro, Step::Capture], Step::Symbolicate), Err("dump-before-redact"));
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


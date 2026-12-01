//! Lab 03-01 — Result pipeline state machine
//!
//! **WHY:** Nested match noise hides which step failed.
//! **WORKED EXAMPLE:** and_then pipeline with step tags.
//! **HARD MODE:** Rebuild; short-circuit on first Err.
//!
//! Failure modes: step-skip-after-err · empty-input · overflow

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepErr {
    Empty,
    BadToken(String),
    Overflow,
    Denied(&'static str),
}

pub fn parse_u32(s: &str) -> Result<u32, StepErr> {
    let t = s.trim();
    if t.is_empty() {
        return Err(StepErr::Empty);
    }
    t.parse::<u32>().map_err(|_| StepErr::BadToken(t.into()))
}

pub fn mul_checked(a: u32, b: u32) -> Result<u32, StepErr> {
    a.checked_mul(b).ok_or(StepErr::Overflow)
}

pub fn authorize(n: u32, max: u32) -> Result<u32, StepErr> {
    if n > max {
        return Err(StepErr::Denied("over-max"));
    }
    Ok(n)
}

pub fn pipeline(raw: &str, factor: u32, max: u32) -> Result<u32, StepErr> {
    parse_u32(raw)
        .and_then(|n| mul_checked(n, factor))
        .and_then(|n| authorize(n, max))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        assert_eq!(pipeline("10", 3, 100).unwrap(), 30);
    }

    #[test]
    fn empty_and_bad_token() {
        assert_eq!(pipeline("  ", 2, 10), Err(StepErr::Empty));
        assert!(matches!(pipeline("x", 2, 10), Err(StepErr::BadToken(_))));
    }

    #[test]
    fn overflow_and_deny() {
        assert_eq!(pipeline("1000000", 1000000, u32::MAX), Err(StepErr::Overflow));
        assert_eq!(pipeline("9", 5, 40), Err(StepErr::Denied("over-max")));
    }
}

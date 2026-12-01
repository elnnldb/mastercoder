//! Lab 03-01 — Rw state gate
//!
//! **WHY:** Writers must exclude readers.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RwState { pub readers: u16, pub writer: bool }

pub fn acquire_read(s: RwState) -> Result<RwState, &'static str> {
    if s.writer { return Err("writer-active"); }
    Ok(RwState { readers: s.readers.saturating_add(1), writer: false })
}

pub fn acquire_write(s: RwState) -> Result<RwState, &'static str> {
    if s.writer || s.readers > 0 { return Err("not-exclusive"); }
    Ok(RwState { readers: 0, writer: true })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_ok() {
        let s = RwState::default();
        let n = acquire_read(s).unwrap();
        assert_eq!(n.readers, 1);
    }

    #[test]
    fn write_blocked() {
        let s = RwState { readers: 2, writer: false };
        assert_eq!(acquire_write(s), Err("not-exclusive"));
    }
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


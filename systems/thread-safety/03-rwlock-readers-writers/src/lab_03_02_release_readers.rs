//! Lab 03-02 — Release readers
//!
//! **WHY:** Leaked reader count starves writers forever.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


use crate::lab_03_01_rw_state_gate::RwState;

pub fn release_read(s: RwState) -> Result<RwState, &'static str> {
    if s.readers == 0 { return Err("no-readers"); }
    Ok(RwState { readers: s.readers - 1, writer: false })
}

pub fn release_write(s: RwState) -> Result<RwState, &'static str> {
    if !s.writer { return Err("no-writer"); }
    Ok(RwState { readers: 0, writer: false })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dec_readers() {
        let s = RwState { readers: 2, writer: false };
        assert_eq!(release_read(s).unwrap().readers, 1);
    }

    #[test]
    fn zero_fail() { assert_eq!(release_read(RwState::default()), Err("no-readers")); }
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


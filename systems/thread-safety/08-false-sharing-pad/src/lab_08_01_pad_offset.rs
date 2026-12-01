//! Lab 08-01 — Pad offset calculator
//!
//! **WHY:** Counters on same line false-share.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub const CACHE_LINE: usize = 64;

pub fn pad_to_line(offset: usize) -> usize {
    (offset + CACHE_LINE - 1) / CACHE_LINE * CACHE_LINE
}

pub fn same_line(a: usize, b: usize) -> bool {
    a / CACHE_LINE == b / CACHE_LINE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pads() { assert_eq!(pad_to_line(1), 64); }

    #[test]
    fn detects_sharing() {
        assert!(same_line(0, 10));
        assert!(!same_line(0, 64));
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


//! Lab 05-01 — align_up
//!
//! **WHY:** Unaligned pointers break atomic wide loads.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn align_up(value: usize, align: usize) -> Result<usize, &'static str> {
    if align == 0 || !align.is_power_of_two() { return Err("bad-align"); }
    Ok((value + align - 1) & !(align - 1))
}

pub fn is_aligned(value: usize, align: usize) -> bool {
    align != 0 && value & (align - 1) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds() { assert_eq!(align_up(9, 8).unwrap(), 16); }

    #[test]
    fn bad_align() { assert_eq!(align_up(1, 3), Err("bad-align")); }

    #[test]
    fn detect() {
        assert!(is_aligned(16, 8));
        assert!(!is_aligned(10, 8));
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


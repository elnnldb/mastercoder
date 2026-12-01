//! Lab 04-01 — Size class lookup
//!
//! **WHY:** Wrong class causes internal fragmentation storms.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub const CLASSES: &[usize] = &[8, 16, 32, 64, 128, 256];

pub fn class_for(requested: usize) -> Result<usize, &'static str> {
    if requested == 0 { return Err("zero"); }
    CLASSES.iter().copied().find(|c| *c >= requested).ok_or("too-large")
}

pub fn internal_waste(requested: usize, class: usize) -> u32 {
    class.saturating_sub(requested) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_smallest_fit() {
        assert_eq!(class_for(10).unwrap(), 16);
        assert_eq!(class_for(64).unwrap(), 64);
    }

    #[test]
    fn zero_fail_closed() {
        assert_eq!(class_for(0), Err("zero"));
    }

    #[test]
    fn waste() { assert_eq!(internal_waste(10, 16), 6); }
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


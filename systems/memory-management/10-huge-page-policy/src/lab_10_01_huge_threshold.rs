//! Lab 10-01 — Huge-page threshold gate
//!
//! **WHY:** Tiny allocs must not consume huge pages.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub const HUGE_MIN: usize = 2 * 1024 * 1024;

pub fn allow_huge(requested: usize, policy_on: bool) -> Result<(), &'static str> {
    if !policy_on { return Err("policy-off"); }
    if requested < HUGE_MIN { return Err("too-small"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_large() { assert!(allow_huge(HUGE_MIN, true).is_ok()); }

    #[test]
    fn small_denied() { assert_eq!(allow_huge(4096, true), Err("too-small")); }

    #[test]
    fn policy_off() { assert_eq!(allow_huge(HUGE_MIN, false), Err("policy-off")); }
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


//! Lab 08-02 — Leak delta budget
//!
//! **WHY:** Positive deltas without release imply leaks.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn leak_delta(prev: u64, now: u64, released: u64) -> i64 {
    now as i64 - prev as i64 - released as i64
}

pub fn over_budget(delta: i64, budget: i64) -> bool { delta > budget }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_growth() {
        assert_eq!(leak_delta(100, 150, 10), 40);
        assert!(over_budget(40, 30));
        assert!(!over_budget(40, 50));
    }

    #[test]
    fn release_reduces() {
        assert_eq!(leak_delta(100, 150, 50), 0);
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


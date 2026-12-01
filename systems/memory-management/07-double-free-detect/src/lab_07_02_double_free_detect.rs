//! Lab 07-02 — Double-free detect
//!
//! **WHY:** Second free must alarm fail-closed.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn try_free(already_free: bool) -> Result<(), &'static str> {
    if already_free { return Err("double-free"); }
    Ok(())
}

pub fn quarantine_hold(age_ms: u32, min_ms: u32) -> bool {
    age_ms < min_ms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_free_ok() { assert!(try_free(false).is_ok()); }

    #[test]
    fn second_free_closed() { assert_eq!(try_free(true), Err("double-free")); }

    #[test]
    fn quarantine_window() {
        assert!(quarantine_hold(5, 10));
        assert!(!quarantine_hold(15, 10));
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


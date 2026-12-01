//! Lab 12-02 — Shutdown cutoff
//!
//! **WHY:** Cutoff prevents infinite drain loops.
//! **WORKED EXAMPLE:** Host façade models executor policy — not unbounded spawn demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn cutoff(elapsed_ms: u64, budget_ms: u64, pending: u32) -> bool {
    pending == 0 || elapsed_ms >= budget_ms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drained() { assert!(cutoff(5, 100, 0)); }

    #[test]
    fn budget_hit() { assert!(cutoff(200, 100, 5)); }

    #[test]
    fn still_draining() { assert!(!cutoff(10, 100, 3)); }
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


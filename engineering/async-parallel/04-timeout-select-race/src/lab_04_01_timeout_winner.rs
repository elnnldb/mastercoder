//! Lab 04-01 — Timeout winner
//!
//! **WHY:** Zero deadlines make everything time out.
//! **WORKED EXAMPLE:** Host façade models executor policy — not unbounded spawn demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn pick_winner(elapsed_ms: u64, deadline_ms: u64) -> Result<&'static str, &'static str> {
    if deadline_ms == 0 { return Err("no-deadline"); }
    if elapsed_ms > deadline_ms { return Err("timeout"); }
    Ok("work")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_wins() { assert_eq!(pick_winner(10, 50).unwrap(), "work"); }

    #[test]
    fn timeout() { assert_eq!(pick_winner(60, 50), Err("timeout")); }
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


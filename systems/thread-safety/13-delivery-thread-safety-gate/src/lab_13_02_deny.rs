//! Lab 13-02 — Deny thread ship
//!
//! **WHY:** Name the first missing gate.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn deny_reason(f: crate::lab_13_01_gate::ThreadShipFlags) -> Option<&'static str> {
    if !f.lock_order { return Some("lock-order"); }
    if !f.hb_logging { return Some("hb-logging"); }
    if !f.cancel_path { return Some("cancel-path"); }
    if !f.barrier_tests { return Some("barrier-tests"); }
    if !f.queue_bounds { return Some("queue-bounds"); }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_13_01_gate::ThreadShipFlags;

    #[test]
    fn picks_first() {
        let f = ThreadShipFlags { lock_order: false, hb_logging: false, cancel_path: true, barrier_tests: true, queue_bounds: true };
        assert_eq!(deny_reason(f), Some("lock-order"));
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


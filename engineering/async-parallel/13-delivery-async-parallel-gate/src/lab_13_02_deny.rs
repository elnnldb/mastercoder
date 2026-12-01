//! Lab 13-02 — Deny async ship
//!
//! **WHY:** Surface first missing readiness flag.
//! **WORKED EXAMPLE:** Host façade models executor policy — not unbounded spawn demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn deny_reason(f: crate::lab_13_01_gate::AsyncShipFlags) -> Option<&'static str> {
    if !f.cancel_tokens { return Some("cancel-tokens"); }
    if !f.timeouts { return Some("timeouts"); }
    if !f.nursery { return Some("nursery"); }
    if !f.backpressure { return Some("backpressure"); }
    if !f.shutdown_drain { return Some("shutdown-drain"); }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_13_01_gate::AsyncShipFlags;

    #[test]
    fn first_missing() {
        let f = AsyncShipFlags { cancel_tokens: true, timeouts: true, nursery: false, backpressure: true, shutdown_drain: true };
        assert_eq!(deny_reason(f), Some("nursery"));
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


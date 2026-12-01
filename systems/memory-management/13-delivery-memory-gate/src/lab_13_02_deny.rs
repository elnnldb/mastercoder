//! Lab 13-02 — Deny memory ship
//!
//! **WHY:** Partial readiness must surface deny reasons.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn deny_reason(f: crate::lab_13_01_gate::MemShipFlags) -> Option<&'static str> {
    if !f.leak_budget { return Some("leak-budget"); }
    if !f.uaf_tags { return Some("uaf-tags"); }
    if !f.oom_policy { return Some("oom-policy"); }
    if !f.huge_page_policy { return Some("huge-page"); }
    if !f.numa_hints { return Some("numa-hints"); }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_13_01_gate::MemShipFlags;

    #[test]
    fn first_missing_wins() {
        let f = MemShipFlags { leak_budget: false, uaf_tags: true, oom_policy: true, huge_page_policy: true, numa_hints: true };
        assert_eq!(deny_reason(f), Some("leak-budget"));
    }

    #[test]
    fn complete_none() {
        let f = MemShipFlags { leak_budget: true, uaf_tags: true, oom_policy: true, huge_page_policy: true, numa_hints: true };
        assert!(deny_reason(f).is_none());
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


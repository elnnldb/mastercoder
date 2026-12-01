//! Lab 00-01 — Ownership vs GC vs RC
//!
//! **WHY:** Wrong mental model hides pauses and UB.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemStrategy { Ownership, Gc, ReferenceCounted }

pub fn classify_strategy(lang: &str, has_gc: bool, shared_mut: bool) -> Option<MemStrategy> {
    if lang == "rust" && !has_gc {
        return Some(MemStrategy::Ownership);
    }
    if has_gc && !shared_mut {
        return Some(MemStrategy::Gc);
    }
    if shared_mut && !has_gc {
        return Some(MemStrategy::ReferenceCounted);
    }
    None
}

pub fn strategy_risk(s: MemStrategy) -> &'static str {
    match s {
        MemStrategy::Ownership => "borrow-check compile cost",
        MemStrategy::Gc => "pause tail latency",
        MemStrategy::ReferenceCounted => "cycles and atomic churn",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_is_ownership() {
        assert_eq!(classify_strategy("rust", false, false), Some(MemStrategy::Ownership));
    }

    #[test]
    fn ambiguous_fail_closed() {
        assert!(classify_strategy("unknown", true, true).is_none());
    }

    #[test]
    fn risk_labels() {
        assert_eq!(strategy_risk(MemStrategy::Gc), "pause tail latency");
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


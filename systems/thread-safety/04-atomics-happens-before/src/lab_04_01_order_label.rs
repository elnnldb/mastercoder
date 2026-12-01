//! Lab 04-01 — Memory order label
//!
//! **WHY:** Wrong labels break happens-before stories.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderLabel { Relaxed, Release, Acquire, SeqCst }

pub fn pairs_store_load(store: OrderLabel, load: OrderLabel) -> bool {
    matches!((store, load), (OrderLabel::Release, OrderLabel::Acquire) | (OrderLabel::SeqCst, OrderLabel::SeqCst))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_acquire() {
        assert!(pairs_store_load(OrderLabel::Release, OrderLabel::Acquire));
    }

    #[test]
    fn relaxed_not_pair() {
        assert!(!pairs_store_load(OrderLabel::Relaxed, OrderLabel::Acquire));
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

